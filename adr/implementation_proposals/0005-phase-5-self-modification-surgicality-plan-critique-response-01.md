# Response 01 — Claude Critique on ADR 0005 Implementation Proposal

- Status: Response (2026.04.09)
- Target critique: `adr/implementation_proposals/0005-phase-5-self-modification-surgicality-plan-critique-01.md`
- Target proposal: `adr/implementation_proposals/0005-phase-5-self-modification-surgicality-plan.md`

This is a point-by-point response. Where I agree, I also note the concrete change made to the proposal.

---

## What we keep (agreement)

- Sequencing A → B → C/D → E is correct and remains unchanged.
- Enforcement is backend-first (CommandBus/tool execution path), with TUI acting as an ergonomic surface.
- ADR 0006 scope remains “hooks only”.
- The layer-purity acceptance criterion stays machine-checkable (`rg "crate::app::" src/app_core` = 0).

---

## Critical issues (resolved)

### 1) Epoch state location was unspecified

Agree. The plan is not implementable without deciding where epoch state lives.

Resolution (proposal updated):
- Commit to sovereign ownership: `ArchonState` will own `self_mod_epoch: Option<SelfModEpochState>`.
- `SelfModEpochState` fields are explicitly listed (intent hash, code revision, dirty flag, files_touched, last_validation, blocked_due_to_skip).

### 2) `tool_policy.rs` integration was not specified

Agree with the underlying concern (enforcement must be explicit), but I propose a small correction:
- `ToolPolicy` today is purely a security confirmation policy (`SecurityConfig` + `ToolCall`) and does not accept session state.
- For self-mod gating we need session-scoped state, so the *primary* enforcement should live in `CommandBus` before tool execution (cannot be bypassed by non-TUI flows).

Resolution (proposal updated):
- Clarified that enforcement lives in `CommandBus` (primary) and `ToolPolicy` remains security-confirmation focused.

### 3) Epoch closure semantics on failing `cargo test` were absent

Agree.

Resolution (proposal updated):
- Epoch becomes “clean/closed” only on **passing** `cargo test`.
- A failing run is recorded but leaves the epoch dirty/open so the agent can continue fixing.
- If the user explicitly “skips”, the epoch becomes blocked and no further repo-mutating tools can run until a validation is executed.

### 4) `app.rs` split (E) was dangerously unscoped

Agree.

Resolution (proposal updated):
- De-scoped a full `src/app.rs` decomposition from Phase 5.
- Kept `src/app_core/render.rs` split as the “mechanical, low-risk” split within Phase 5.
- Allowed at most one additional isolated extraction (optional) using the already-established `src/app/key_router.rs` pattern, if needed for Phase 5 features.

---

## Significant issues (resolved / adjusted)

### 5) Intent plan schema’s `impact_set` required field was fragile

Agree.

Resolution (proposal updated):
- Replaced required `impact_set` with optional `impact_advisory?`.
- Added explicit rationale: OMEN will record post-hoc “files touched” from tool outputs at epoch end.

### 6) Guardrail A2 timing conflated with C enforcement

Agree.

Resolution (proposal updated):
- Marked A2 as **integration** and explicitly stated it becomes meaningful once C/D enforcement exists.

### 7) Skip-validation creates a confusing state

Agree.

Resolution (proposal updated):
- The blocked state is now named and spelled out: `blocked_due_to_skip` blocks repo-mutating tools until a validation is run.

### 8) C vs F persistence framing mismatch

Agree.

Resolution (proposal updated):
- Standardized language: intent/epoch/validation records are persisted using the existing artifact/audit persistence model.

---

## Minor issues (resolved / accepted)

### 9) Too many required fields

Agree.

Resolution (proposal updated):
- Reduced required fields to the load-bearing subset.
- Made `why_now`, `non_goals`, `notes_for_reviewer` optional.

### 10) No ADR update trigger

Agree.

Resolution (proposal updated):
- Added an “ADR hygiene” section describing the Draft → Accepted update and implementation-notes additions when Phase 5 ships.

### 11) `render.rs` split vs `app.rs` split risk difference

Agree.

Resolution (proposal updated):
- Explicitly categorized `render.rs` split as mechanical/low-risk and de-scoped `app.rs` split for Phase 5.

---

## ADR 0006 implication added: code revision

Agree (and important).

Resolution (proposal updated):
- Added `code_revision` (git hash) to the intent/epoch record set (`git rev-parse HEAD` at epoch start).

