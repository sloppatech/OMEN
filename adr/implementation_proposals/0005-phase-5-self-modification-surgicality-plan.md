# Implementation Proposal — ADR 0005: Self‑Modification Ergonomics + “Surgicality” Hardening

- Status: Proposal (2026.04.09)
- Owner: repo maintainers
- Related:
  - `adr/0005-phase-5-self-modification-surgicality-and-llm-ergonomics.md`
  - `adr/0006-asi-evolve-closed-loop-omen-eval-and-analyzer.md` (hooks only; no full loop yet)
  - `standards/CRITIQUE_FRAMEWORK.md`

This document proposes a **decision-complete** implementation plan for ADR 0005 to be critiqued and revised before execution.

---

## Summary

Phase 5 hardens OMEN for safe self-modification by introducing:

1) **Guardrails first** (tests + enforcement) so later refactors stay safe.
2) **Layer purity**: `src/app_core/**` must not depend on UI shell types in `src/app.rs`.
3) **Self-modification workflow** as a first-class, auditable concept:
   - a required “intent plan”
   - an edit epoch boundary
   - default validation gate: `cargo test`
4) **Surgical edit surfaces**: split large modules only after guardrails exist.
5) **ADR 0006 “bleed”**: emit structured artifacts so a future analyzer/eval loop can reuse the data without retrofits.

Locked defaults (from maintainers):
- Validation default: **`cargo test`**
- Enforcement: **backend (ToolPolicy/CommandBus) first**, then **TUI UX**
- Priority: **guardrails first**, then module splits

Amendments:
- Revised after `adr/implementation_proposals/0005-phase-5-self-modification-surgicality-plan-critique-01.md`.
- Revised after `adr/implementation_proposals/0005-phase-5-self-modification-surgicality-plan-critique-reply-03.md` (final sign-off).

---

## Implementation Plan (Incremental)

### A) Guardrails (tests/lints) — block regressions early

**Goal:** Make it difficult for self-modification (or refactors) to introduce unsafe coupling or invisible invariants.

1) Add a guardrail test directory (one concern per file), e.g.:
   - `src/app_core/guardrails_tests/`
2) Add tests that fail if:
   - `src/app_core/**` imports `crate::app::` (hard layer boundary)
   - (integration) repo-mutating tools are executed without a recorded self-mod intent plan (see C/D)
3) Add a size guardrail for new files:
   - New files should be under ~20KB.
   - Known debt exemptions remain allowed (do not block existing known-large modules).
4) Add a “one tool per file” guardrail (if not already fully enforced) for built-in tools.

**Acceptance:**
- `cargo test` fails immediately if `app_core` starts importing UI shell types again.
- The “intent required” integration test passes once C/D enforcement exists.

---

### B) Layer purity — remove `app_core -> app.rs` type dependencies (no behavior change)

**Goal:** Ensure core state + rendering can be reasoned about and edited without dragging in the UI shell.

Known current violations (must become zero):
- `src/app_core/state/artifact.rs` imports `crate::app::Artifact`
- `src/app_core/state/tool.rs` imports `crate::app::ToolLogEntry`
- `src/app_core/render.rs` references `crate::app::Artifact` via `ArtifactDrawState`

**Decision:** Move shared types out of `src/app.rs` into stable modules and update call sites.

1) Move `Artifact` out of `src/app.rs` into `src/app_core/state/artifact.rs` (or `src/app_core/types/artifact.rs` if a `types/` namespace is preferred).
2) Move `ToolLogEntry` out of `src/app.rs` into `src/app_core/state/tool.rs` (or `src/app_core/types/tool_log.rs`).
3) Update `src/app.rs` to import those moved types from their new locations.
4) Update `src/app_core/render.rs` and any other `app_core` modules to reference the moved types via `app_core`, not `app`.

**Acceptance:**
- `rg "crate::app::" src/app_core` returns zero matches.
- No behavior changes: UI remains functionally identical.

---

### C) Self-modification “intent plan” — required and persisted (backend enforced)

**Goal:** Any autonomous code changes must be preceded by an explicit, replayable statement of intent and risk.

Add a new tool (one file):
- `src/agent/tools/repo/self_mod_intent_plan.rs`
- Tool name: `self_mod_intent_plan`

Tool arguments schema (minimal required + optional fields for reduced friction):
- `goal: string`
- `risk_level: "low" | "medium" | "high"`
- `validation: { required: string[] }` (default includes `cargo test`)
- `rollback_plan: string`

Optional fields:
- `why_now?: string`
- `non_goals?: string[]`
- `notes_for_reviewer?: string`
- `impact_advisory?: { files?: string[], notes?: string }`

Rationale:
- The agent often cannot pre-declare the full impact set. OMEN will auto-record a post-hoc “files touched” set from tool outputs at epoch end (D/F).

Persistence & audit:
- Persist the plan as a hash-addressed artifact (JSON + human-readable summary) using the existing artifact/audit persistence model.
- Emit a domain/system event that records:
  - `intent_hash`
  - timestamp
  - session id
  - `code_revision` (git commit hash at epoch start; see F)

Enforcement:
- Enforcement lives in `CommandBus` (primary) before tool execution. `ToolPolicy` remains security-confirmation focused; it does not currently accept session state and should not be overloaded.
- `CommandBus` denies any repo-mutating tool call unless the current session has a recorded intent plan for the active epoch (see D).
- Enforcement uses a **snapshot-in pattern**: `agent_orchestrator.rs` reads the relevant fields from `ArchonState` and passes a `SelfModGateSnapshot` to the tool execution path. `CommandBus` stays stateless and testable with injected policy parameters.

`SelfModGateSnapshot` (decision-complete):
- `intent_hash: Option<String>`
- `epoch_dirty: bool`
- `blocked_due_to_skip: bool`
- `code_revision: Option<String>`

Gate logic applied at tool execution time:
- Repo-mutating tools require `intent_hash.is_some()`.
- Repo-mutating tools are denied if `blocked_due_to_skip`.
- **Exempt from gate:** `self_mod_abandon_epoch` and the validation command path. These must never be blocked, as they are the only exits from a blocked epoch state.

Add a second new tool (one file):
- `src/agent/tools/repo/self_mod_abandon_epoch.rs`
- Tool name: `self_mod_abandon_epoch`

Tool arguments schema:
- `reason: string` (required)

Behavior:
- Emits `EpochAbandoned { intent_hash, code_revision, reason }` and persists a small JSON artifact.
- Clears `self_mod_epoch` from `ArchonState`.
- Does **not** require `cargo test` to pass.
- Does **not** imply a clean state — it is an explicit operator discard/reset action.
- Exempt from the `SelfModGate` check; callable in any epoch state, including `blocked_due_to_skip=true`.
- The action must be explicit (tool call or TUI confirm); it is never triggered automatically.

**Acceptance:**
- Attempting `write_file` / `search_replace` without intent plan fails deterministically with a clear error.
- `self_mod_abandon_epoch` succeeds even when `blocked_due_to_skip=true`.

---

### D) Edit epochs + validation gating — default `cargo test` (backend enforced, TUI-assisted)

**Goal:** Make changes batchable, auditable, and validation-gated by default.

Introduce an “Edit Epoch” concept in state (session-scoped) owned by the sovereign reducer:
- Epoch begins when the first repo-mutating tool is executed after an intent plan is recorded.
- Epoch ends when validation runs and the result is recorded.

State location (decision complete):
- Add `self_mod_epoch: Option<SelfModEpochState>` to `ArchonState`.
- `SelfModEpochState` contains:
  - `intent_hash: String`
  - `code_revision: String` (git hash captured at epoch start)
  - `dirty: bool`
  - `files_touched: Vec<String>` (post-hoc, aggregated)
  - `last_validation: Option<{ command: String, ok: bool, exit_code: i32, elapsed_ms: u64 }>`
  - `blocked_due_to_skip: bool`

Rules:
1) Repo-mutating tools require an intent plan.
2) After any repo-mutating tool executes, the epoch becomes **dirty**.
3) When the user/agent finishes an edit batch (or on tool-batch completion), OMEN requires validations:
   - Default required validation: `cargo test`
   - Validation result is persisted as an event + artifact (stdout/stderr tail + exit code + elapsed ms).
4) Skipping validation is allowed only via an explicit user action (TUI prompt), and results in:
   - `ValidationSkipped` being recorded
   - epoch enters a **blocked** state: further repo-mutating tools are blocked until a validation is run (prevents “infinite unvalidated drift”)

Epoch closure semantics (decision complete):
- A **passing** `cargo test` is required for the epoch to become “clean/closed”.
- A **failing** `cargo test` records the failure and keeps the epoch dirty/open (so the agent can continue fixing), but does **not** mark the epoch clean.
- If the epoch is blocked_due_to_skip, no further repo-mutating tools are allowed until a validation is run (pass or fail). (If fail, the epoch remains open; if pass, it becomes clean.)

Backend enforcement location:
- ToolPolicy/CommandBus: cannot be bypassed by non-TUI entrypoints.

TUI UX (phased after backend enforcement exists):
- After a dirty epoch and the tool batch ends, show an overlay:
  - Summary: intent hash, files touched (from tool outputs), required validations
  - Buttons: `[ Run cargo test ] [ Skip (blocks further edits) ]`
- Pipe output into Debug pane and expose “last validation status” in the Health overlay.

**Acceptance:**
- Default path runs `cargo test` before OMEN allows further self-mod changes.

---

### E) Surgical edit surfaces — refactor only after guardrails (locality improvements)

**Goal:** Reduce blast radius and improve LLM/human edit locality.

Sequence (must be in this order):
1) Guardrails (A)
2) Layer purity moves (B)
3) Self-mod workflow + gating (C/D)
4) Then refactor splits:
   - Split `src/app_core/render.rs` into `src/app_core/render/{mod,panes,overlays}/*.rs` (mechanical, low-risk).
   - **De-scope** a full `src/app.rs` decomposition for Phase 5. Phase 5 may extract *one additional* isolated slice (if needed) using the existing `src/app/key_router.rs` pattern, but the full split is tracked for a later phase once guardrails have baked.

Constraints:
- New files should remain small and single-purpose (target < 20KB).
- Every split must be “behavior-preserving” until a dedicated ADR/PR intentionally changes UX.

**Acceptance:**
- New code additions are localized; diffs rarely touch unrelated areas.

---

### F) ADR 0006 “bleed” hooks — emit structured self-mod artifacts for future analyzer/evals

**Goal:** Make Phase 5 produce analyzable signals without implementing full evolutionary loops yet.

Persist structured records (JSON artifacts + events) for:
- intent plan recorded
- epoch started/ended
- files touched count
- tool count
- validation run result (exit code, elapsed ms, command)
- code revision (`git rev-parse HEAD`) recorded at epoch start

Expose minimal observability:
- Health overlay shows:
  - last intent hash
  - last epoch dirty/clean state
  - last validation status

**Acceptance:**
- A future Analyzer pass (ADR 0006) can compute metrics and recommendations purely from persisted artifacts/events.

---

## ADR hygiene (implementation bookkeeping)

When A–F ship:
- Update `adr/0005-phase-5-self-modification-surgicality-and-llm-ergonomics.md`:
  - Status: Draft → Accepted
  - Add an “Implemented (rolling)” section with concrete modules/tests/tools added
- Ensure any new config keys (if introduced) are documented in the user guide (if applicable).

---

## Test Plan

1) `cargo test`:
   - guardrails: no `app_core -> app` imports
   - guardrails: self-mod gating invariants (intent required, validation required)
2) Targeted integration tests:
   - “edit tool denied without intent plan”
   - “dirty epoch blocks further edits until validation”
   - “skip validation records event and blocks further edits”
   - “abandon epoch clears state and allows new intent plan regardless of blocked_due_to_skip”
   - “validation command path is never blocked by SelfModGate”
3) Manual TUI smoke:
   - perform a small edit workflow and confirm the validation overlay and result persistence

---

## Notes / Non-goals (Phase 5)

- No unbounded self-mod autonomy without gates.
- No full ASI-EVOLVE-style population search; only the substrate signals/hooks are introduced.
- No mandatory multi-host infra; Phase 5 remains single-machine-first.
