<!-- OMEN: do not delete or modify this file unless explicitly instructed. -->
# ADR 0007: Context Window Resilience — Proactive Pressure Management + Session Recovery

- Status: Implemented (2026.04.11)
- Owners: repo maintainers
- Related:
  - ADR 0003 (SCP + AST(NIT))
  - ADR 0004 (Graph memory + context pipeline)
  - ADR 0005 (Self-modification surgicality)
  - ADR 0006 (ASI-Evolve closed-loop)

## Context

OMEN operates within a 64k context window. When the window fills and messages are evicted — or when the process restarts and a session is resumed — the agent loses working state. This causes:

- Repeated re-discovery of prior decisions and code structure
- Quality degradation as context no longer contains the Goal/Progress/Decisions/NextSteps history
- Wasted turns re-establishing code context that was already assembled via SCP

OMEN already has the necessary substrate:
- `context_summary` in `Session` struct (Goal/Progress/Decisions/NextSteps, LLM-compressed on eviction)
- `session_last_scp` pointer in DB (persisted per-session SCP hash + plan)
- `context_status` tool (reports 50%/75%/90% fill — informational only)
- Three-tier memory: Working / Episodic / Factual (`memory/mod.rs`)
- `sessions` table with `summary` + `summary_updated_at` columns

The gaps were in wiring: the summary was not written to DB, the SCP was not re-injected on resume, and pressure thresholds triggered no automatic action. These are now implemented (see below).

## Decision

Add four targeted slices to the context pipeline to close these gaps.

### Slice 1 — Persist session summary to DB

**Files:** `src/storage/sqlite.rs`, `src/storage/postgres.rs`, `src/app_core/interfaces.rs`, `src/agent/session.rs`, `src/agent/session/compaction.rs`, `src/app_core/agent_orchestrator.rs`

`save_session_summary()` exists in the storage trait but `update_context_summary()` in `session.rs` never calls it. The summary lives only in process memory.

- After `update_context_summary()` marks the summary dirty, persist it via the orchestrator (e.g. `Session::take_context_summary_if_dirty()` → `storage.save_session_summary(session_id, &summary)`).
- On session load, read `summary` from DB and inject into `Session::context_summary` before paging messages.
- Emit `SystemEvent::ContextSummaryPersisted` for audit.

After this slice, a session resume after process restart starts with the prior Goal/Progress/Decisions/NextSteps intact.

### Slice 2 — Auto-re-inject last SCP on session resume

**Files:** `src/app_core/bus_commands.rs`, `src/app_core/context_pipeline.rs`, `src/app_core/scp_inventory.rs`

`session_last_scp` is persisted to DB per session. On resume, the SCP is not re-injected until the next user turn triggers `maybe_inject_structured_context()` — wasting a turn.

- In the session-load path of `bus_commands.rs`, after history is loaded, call `scp_inventory.get_session_last_scp(session_id)`.
- If a hash exists and has not been injected into the loaded history, render it via `ScpLoadTool` and call `set_structured_context_prompt()`.
- Reuse existing `SystemEvent::StructuredContextInjected` with a `source: "resume"` annotation.

### Slice 3 — Proactive pressure action at 75% threshold

**Files:** `src/agent/session.rs`, `src/app_core/agent_orchestrator.rs`, `src/memory/mod.rs`, `src/ui/render.rs`

`context_status` already computes fill % and thresholds. No automatic action is taken.

- At end of each agent turn, check estimated context fill.
- At ≥75%: proactively summarize+remove the oldest messages until the estimated usage falls under a soft target (≈65% of budget), then promote all Working-tier memory items to Episodic. Emit `SystemEvent::ContextPressureAction { threshold_pct: 75, actions }`.
- At ≥90%: surface a visible CRITICAL indicator in the TUI health overlay.
- No change to existing eviction logic or `cap_history()`.

### Slice 4 — Graceful summary generation failure

**Files:** `src/agent/session/compaction.rs` (`update_context_summary`), `src/app_core/agent_orchestrator.rs`

If the LLM summarization call fails during paging, the turn must fail fast rather than silently dropping messages.

- On failure during paging: abort the turn and emit `SystemEvent::ContextSummaryFailed { reason }` (so the UI can surface a warning).
- On failure during post-turn pressure compaction: emit `SystemEvent::ContextSummaryFailed { reason }` and keep existing history intact (no silent dropping).

## Non-goals

- Changing eviction order or `cap_history()` logic.
- Changing SCP pipeline determinism.
- Changes to GraphStore (already persistent and deterministic; re-planning from it is already supported).
- ADR0005 self-modification scope.

## Success criteria

- Session resume after process restart: summary present in paged messages without a new user turn.
- Session resume after process restart: SCP code context present immediately.
- Context at 75%+: Working memory items appear in Episodic after turn completes.
- Simulated LLM summarization failure: turn aborts without sending an LLM request, history remains intact, and Health overlay shows a visible error.

## Implemented (rolling)

- 2026.04.09 — Slice 1: Persist `Session.context_summary` to DB on updates; emit `SystemEvent::ContextSummaryPersisted`.
- 2026.04.09 — Slice 2: Add `context_pipeline.inject_on_resume` (default false) and re-inject last SCP on `LoadSession`; emit `StructuredContextInjected { source: "resume" }`.
- 2026.04.09 — Slice 3: After each agent turn, at ≥75% run pressure compaction + promote Working→Episodic; publish `SystemEvent::ContextPressureAction`; Health overlay shows % + severity.
- 2026.04.09 — Slice 4: Summary generation failure during paging now aborts the turn and surfaces an error (no silent dropping).
