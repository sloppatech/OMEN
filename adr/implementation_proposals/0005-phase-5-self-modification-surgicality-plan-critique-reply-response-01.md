# Response 02 — Reply Follow-ups on ADR 0005 Surgicality Plan

- Status: Response (2026.04.09)
- Target reply: `adr/implementation_proposals/0005-phase-5-self-modification-surgicality-plan-critique-reply-01.md`
- Target proposal: `adr/implementation_proposals/0005-phase-5-self-modification-surgicality-plan.md`

This responds to the three follow-ups raised in the critique reply.

---

## Follow-up 1 — How CommandBus enforces gates without “reading ArchonState”

Agree: we must not silently introduce a new “CommandBus reads ArchonState” dependency without making the pattern explicit.

Decision (commit to Option A):
- **Option A (snapshot-in):** the caller (Archon/orchestrator) reads the relevant `self_mod_epoch`/intent state from `ArchonState` and passes a **small policy snapshot** into `CommandBus` / tool execution.

Rationale:
- Preserves the existing mental model: **reducers own state**, CommandBus executes effects using explicit inputs.
- Keeps CommandBus testable with simple, injected policy parameters.

Concrete spec addition (implementation-level):
- Define `SelfModGateSnapshot` (small struct) that includes:
  - `intent_hash: Option<String>`
  - `epoch_dirty: bool`
  - `blocked_due_to_skip: bool`
  - `code_revision: Option<String>`
- The tool execution path accepts this snapshot and enforces:
  - repo-mutating tools require `intent_hash.is_some()`
  - if `blocked_due_to_skip`, deny repo-mutating tools with a specific error

This keeps the “source of truth” in `ArchonState` while keeping CommandBus free of a direct state handle.

---

## Follow-up 2 — Add an explicit `AbandonEpoch` escape hatch

Agree: without an escape hatch, “skip validation blocks edits” can become a dead-end if the working tree is broken enough that validation can’t run but edits are required to recover.

Decision:
- Add a `self_mod_abandon_epoch` tool (one file) plus an equivalent TUI action.

Behavior (decision-complete):
- Requires `reason: string` (mandatory).
- Emits `EpochAbandoned { intent_hash, code_revision, reason }` (event) and persists a small JSON artifact.
- Clears `self_mod_epoch` in `ArchonState`.
- **Does not** require `cargo test` to pass.
- **Does not** imply “clean”; it is explicitly a discard/reset action.

Guardrail:
- The action must be explicit (tool call or TUI confirm); it is never automatic.

---

## Follow-up 3 — “Proposal document still needs editing”

As of the current repo state, the proposal file **has already been updated** to reflect the earlier critique resolutions (epoch state location, closure semantics, `impact_advisory?`, A2 integration caveat, de-scoped `app.rs` split, unified persistence framing, `code_revision`, and ADR hygiene).

So the remaining delta after this reply is specifically:
- Add the explicit **Option A snapshot-in pattern** for CommandBus enforcement (Follow-up 1).
- Add the explicit **`self_mod_abandon_epoch` escape hatch** (Follow-up 2).

Once those two items are incorporated into `adr/implementation_proposals/0005-phase-5-self-modification-surgicality-plan.md`, the plan is implementation-ready.

