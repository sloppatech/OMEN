<!-- OMEN: do not delete or modify this file unless explicitly instructed. -->
# ADR 0005: Phase 5 — Self-Modification Ergonomics + “Surgicality” Hardening

- Status: Implemented (2026.04.11)
- Owners: repo maintainers
- Related:
  - ADR 0001 (Sovereign core)
  - ADR 0002 (Guardrails + ToolRegistry decomposition)
  - ADR 0003 (SCP + AST(NIT))
  - ADR 0004 (Graph memory + context pipeline)

## Context

OMEN has been explicitly structured to be easy for LLMs (and humans) to work on:

- sovereign state + explicit side effects
- event/audit-first operation
- “one tool per file” convention for surgical diffs
- guardrail tests encoding invariants

Phase 3’s refactor significantly improved locality by extracting routers, rendering, and state containers.

However, there remain a small number of coupling seams and ergonomics issues that are acceptable for Phase 4,
but become important once Phase 5 introduces **self-modification** (agent editing code with high autonomy).

Self-modification increases the cost of:

- unclear ownership boundaries (UI vs core types)
- hidden invariants (not captured in tests)
- overly-large modules where edits are risky
- non-deterministic behavior that reduces replayability

## Decision (Phase 5)

In Phase 5, we will harden the codebase for safe self-modification by introducing:

1. **Surgical edit surfaces**: prefer small, well-named modules with minimal fan-in/fan-out.
2. **Layer purity**: ensure `app_core` state/types do not depend on UI shell types (`src/app.rs`).
3. **Self-modification guardrails**:
   - compile/test-gated application of patches
   - static “no side effects in reducers” checks remain enforced by convention + tests
   - explicit invariants for tool orchestration + SCP generation remain covered by tests
4. **Explainability of change intent**:
   - every self-modification must produce an “intent plan” (what/why/risk)
   - impact set + validation plan (build/tests) required before applying edits

This ADR intentionally defers concrete implementation to Phase 5 planning to avoid scope creep in Phase 4.

## Relevant research

**GEPA: Reflective Prompt Evolution Can Outperform Reinforcement Learning** (arXiv:2507.19457, accepted ICLR 2026 Oral)

GEPA replaces sparse RL reward signals with natural language reflection: the agent samples trajectories (reasoning steps, tool calls, outputs), reflects on them in natural language to identify what went wrong and why, proposes prompt modifications, and synthesizes lessons from the Pareto frontier of its own attempts. Results: outperforms GRPO by 6% on average (up to 20%) with up to 35× fewer rollouts, and exceeds MIPROv2 by over 10%.

**Relevance to ADR0005:**

- The "intent plan (what/why/risk)" requirement for every self-modification maps directly to GEPA's reflection step — structured natural language reasoning about an attempt before committing to a change.
- The "impact set + validation plan required before applying edits" discipline is analogous to GEPA's plan-before-act loop.
- GEPA's rollout efficiency (35×) is directly relevant to OMEN's single-GPU constraint: self-improvement without large rollout budgets.
- The planned "self-mod patch application" command (stage diff → run tests → audit) is a natural host for GEPA-style reflection: when `cargo test` fails, reflect on compiler/test output in natural language to generate a corrected patch rather than treating failure as a scalar signal.

**Constraint to note:** GEPA optimizes prompts (system prompts / instructions), not source code directly. In OMEN's context the technique applies at the *patch-generation prompt* level — reflecting on why a generated patch failed and improving the prompt that produced it — rather than rewriting the patch content directly via RL.

## Implemented (rolling)

### 2026.04.09 — Phase 5 initial slice: layer purity + selfmod gating + guardrails

- Layer purity: removed `app_core -> src/app.rs` coupling by moving UI-shell structs out of `src/app.rs`:
  - `Artifact` moved to `src/ui/artifact.rs`.
  - `ToolLogEntry` moved to `src/ui/tool_log.rs`.
  - All `src/app_core/**` references updated to avoid `crate::app::*` types.
- Self-modification guardrails (configurable):
  - Added `config.selfmod.enabled` (default `false`) plus defaults for validation and apply strategy.
  - Added DB-backed selfmod plan inventory (SQLite + Postgres).
  - Added tools:
    - `selfmod_plan`: intent + change plan with deterministic impact + validation plan.
    - `selfmod_apply`: apply with validation + rollback on failure (supports `strategy=inplace` and `strategy=git_worktree`).
  - Enforced gating: when `config.selfmod.enabled=true`, direct mutation tools (`write_file`, `search_replace`, `append_file`) refuse and instruct using `selfmod_plan` + `selfmod_apply`.
- LLM ergonomics guardrail tests:
  - Added a guardrail test that fails if any `src/app_core/**` code references `crate::app::*` (prevents regressions).

### 2026.04.09 — Phase 5 next slice: staged diff + richer apply audit

- `selfmod_plan` now computes and persists a unified diff preview for each proposed change (staged diff preview before apply).
- `selfmod_apply` now records the explicit list of touched files in its persisted apply metadata.
- `selfmod_apply` now persists richer audit context (intent + SCP hash + impact summary) alongside validation results.

### 2026.04.10 — Phase 5 next slice: isolated validation + worktree cleanup

- Implemented `selfmod_apply` `strategy=git_worktree`:
  - validates changes in an isolated git worktree under `.omen/selfmod-worktrees/<plan_id>`
  - requires a clean repo (`git status --porcelain` empty)
  - on validation failure: keeps the worktree for inspection; main repo remains unchanged
- Added `selfmod_cleanup` tool to prune accumulated `.omen/selfmod-worktrees/*` worktrees.
- Wired deterministic cognition base injection (ADR 0006) so the agent always has current ADR/tool priors during self-modification turns.

### 2026.04.09 — Phase 5 next slice: module-size guardrails for surgicality

- Added a guardrail test enforcing size limits for designated Phase 5 “selfmod” modules (keeps edit surfaces small and localized).

### 2026.04.09 — Phase 5 next slice: tool allowlist steering when selfmod enabled

- When `selfmod.enabled=true`, OMEN now hides direct repo-mutation primitives from the LLM-visible tool allowlist for edit/patch turns, steering toward the gated `selfmod_plan` → `selfmod_apply` flow.

### 2026.04.09 — Phase 5 next slice: reduce core→ui coupling (render/layout)

- Moved UI rendering utilities out of `app_core` into `ui` to keep core surfaces smaller and reduce cross-layer imports.
- Moved pane layout state out of `app_core` into `ui` (it is used by the TUI shell, not the sovereign core).
- Added a guardrail test restricting `app_core -> ui` imports to a small allowlist (`artifact`, `tool_log`, and `theme`).

### 2026.04.09 — Phase 5 next slice: selfmod gating for agent edits + escape hatch

- Selfmod gating is configurable for agent-initiated repo mutations (LLM tool calls).
- Default remains **off** (`config.selfmod.enabled=false`); when enabled, mutation primitives are gated.
- Added a session-scoped escape hatch to allow direct mutation primitives temporarily via Security Settings.
- Direct mutation tools now enforce gating only for agent-origin tool calls; user-origin tool calls remain allowed.

### 2026.04.09 — Phase 5 first real selfmod run: observations + open issues

First end-to-end SML execution (menu.rs `set_unsafe_selfmod_status` change attempt):

**Issue 1 — selfmod_plan payload too large (root blocker)**
- Model generated large `new_content` blobs; calls failed near-instantly (0s) suggesting early validation/size rejection before diff or graph stages ran.
- Fix: accept file-level diffs (unified diff format) instead of full content blobs so payload size is O(change) not O(file). Alternatively raise `diff_max_chars` as a stopgap.

**Issue 2 — Post-compaction context loss → create_plan fallback** ✅ RESOLVED
- After context compaction, the agent lost selfmod tool context and fell back to `create_plan` (base system prompt default). The fallback plan contained a hallucinated premise (nonexistent bare `.unwrap()` calls).
- Fix: `apply_selfmod_gating_to_allowlist` in `agent_orchestrator.rs` already calls `allow.remove("create_plan")` for `RouterIntent::EditPatch` when `selfmod.enabled=true`. Confirmed present — Issue 2 was already implemented.

**Issue 3 — Audit log does not capture tool call events**
- `audit.jsonl` contained only the final `create_plan` call; intermediate `selfmod_plan`/`selfmod_apply` attempts were absent. Tool calls are not being audit-logged at the right level, or the log is cleared between sessions.
- Fix: ensure tool call entry/exit events are written to the audit log before context compaction can evict them. Required before SML loop is reliable enough to leave unattended.

Priority: Issue 1 → Issue 2 → Issue 3.

### 2026.04.09 — First confirmed fully autonomous selfmod run

OMEN executed a complete autonomous self-repair cycle without human guidance:

1. Detected the module size guardrail deadlock (`selfmod_plan.rs` at 711 lines, limit 650).
2. Identified the solution: extract the `#[cfg(test)]` block to a sibling file `selfmod_plan_tests.rs`.
3. Created a `selfmod_plan` with correct unified diff.
4. Executed `selfmod_apply`, which ran `cargo test` and confirmed the change.
5. Verified `selfmod_plan.rs` at 605 lines — within the guardrail.

This is the first end-to-end SML loop where the agent (a) hit a real blocker, (b) diagnosed the cause without human hints, (c) produced a valid plan, and (d) applied it successfully.

**Observations:**
- Throughput at ~10 tok/s (single GPU, quantized model) made the loop slow but correct.
- The module size guardrail served its intended purpose as a forcing function for surgical decomposition.
- 650 LOC is the right limit for selfmod surfaces. Applying it globally would immediately fail most of the codebase — tiered limits by category are now in ADR 0008.

### 2026.04.09 — Audit log investigation: corrections to first-run observations

**Issue 3 correction:**
The audit log at `~/.config/omen/health/audit.jsonl` IS capturing tool call events (512KB of data confirmed). The confusion arose from examining the project-root `audit.jsonl` (a UI tail snapshot), not the real log. Issue 3 as stated is resolved.

**Remaining audit log quality issues (fixed):**
- `audit.rs` stored entries as `format!("{:?}", entry)` (Debug strings) rather than JSON values — made log hard to query with standard tools. Fixed: entry field changed to `serde_json::Value`.
- `audit.rs` opened the file per-write inside the receiver loop — inefficient and silently dropped entries on open failure. Fixed: persistent file handle opened once before the loop.

**Selfmod failure root cause (from audit log) — fixed:**
The model was sending `unified_diff` in `changes[]` — the schema already accepted it, but `apply_unified_diff` failed with context-line mismatches when the model's diff header line numbers didn't match the actual file (model generates diffs from approximation, not live file reads). Fixed: added fuzzy offset search (`±50 lines`) to `apply_unified_diff` — same mechanism as `patch --fuzz`. When a hunk doesn't land at the declared line, the function searches nearby for where the context+deletion lines actually match and applies from there. Issue 1 resolved.

**Codex analysis:**

GEPA aligns with OMEN's direction if treated as a prompt-optimization layer *over* OMEN's existing audited trajectories — not as "let the agent freely evolve itself" — and if reproducibility/safety constraints are added that GEPA itself does not enforce.

*Where GEPA matches OMEN well:*

- **Same substrate: modular systems + tool traces.** GEPA targets compound AI systems composed of multiple LLM modules interleaved with tool calls, and learns from serialized trajectories (reasoning, tool calls, tool outputs). This maps directly onto OMEN's architecture.
- **Rich textual feedback, not scalar reward.** GEPA's feedback function returns numeric score + text feedback (e.g. compiler errors, rubric failures) and uses an LLM to reflect and update the responsible module prompt. That is OMEN's "run tests/build → capture output → reflect → propose next step" loop.
- **Rollout efficiency.** GEPA is motivated by rollout cost in tool-using systems and reports large gains with fewer rollouts vs GRPO — consistent with OMEN's single-machine constraints.

*Main alignment risk:*

OMEN cares about determinism and replayability. GEPA's core loop includes stochastic elements (candidate selection from a Pareto frontier, stochastic minibatch sampling), so "why did the system change?" can become hard to reproduce unless OMEN wraps GEPA with strict logging and seeding.

The GEPA paper itself addresses this in its inference-time search experiments by eliminating generation stochasticity "by operating under a cache" so improvements reflect prompt updates rather than sampling noise. That is the required operational mode for OMEN: **temperature control + caching + full trace capture**.

*Operational requirements for safe adoption:*

- Prompt-version hashing (every prompt state is content-addressed, same as SCP artifacts).
- Fixed seeds / deterministic minibatch substitutes so evolution steps are replayable.
- Hard safety constraints so prompt evolution cannot "optimize away" guardrails.

**Qwen3.5-35B-A3B (via OMEN) — areas of concern (ADR0005 review):**

1. **LLM prompt stability.** The agent's ability to generate correct patches depends heavily on prompt quality. Prompts should be versioned with content-addressed hashes (same pattern as SCPs), and prompt evolution should run in a controlled environment where only validated updates propagate.

2. **Determinism vs. stochasticity.** GEPA uses stochastic sampling for efficiency, but OMEN prioritizes determinism. Strict temperature control, caching, and seeding are required whenever the agent attempts self-modification to ensure reproducibility.

3. **LLM ergonomics lints.** The proposed lints (module size limits, forbidden cross-layer imports) are good but should be automated in CI. Keep them actionable and not overly restrictive.

4. **Scope creep risk.** Phase 5 is still draft with deferred concrete implementation. The initial slice (selfmod plan/apply + layer purity) must remain the priority before expanding into more complex self-mod workflows.

## Candidate tasks (non-binding until Phase 5 planning)

- ✅ Move `Artifact` (and other UI-only structs) out of `src/app.rs` into a UI module and prevent `app_core` state from depending on UI shell types.
- ✅ Add a “self-mod patch application” command that:
  - stages diffs
  - runs `cargo test` (or scoped tests) before acceptance
  - audits patch metadata (SCP hashes, impacted files, tool calls)
- Add a small set of “LLM ergonomics” lints/tests:
  - ✅ module size limits for designated layers
  - ✅ restrict cross-layer imports (core → ui allowlist; core must not depend on UI shell)

## Success criteria

- Self-modification PRs are small, localized, and test-gated by default.
- Core invariants remain stable across autonomous edits.
- Replay/debug includes: SCP hashes, impact set, and validation results for each self-mod change.
