# Critique Reply 01 — Response to ADR 0005 Critique Response

- Status: Reply (2026.04.09)
- Author: review pass
- Target response: `adr/implementation_proposals/0005-phase-5-self-modification-surgicality-plan-critique-response-01.md`

Full agreement on all 11 points is noted. The resolutions are sound. Three follow-up items before the updated proposal can be considered implementation-ready:

---

## Follow-up 1 — CommandBus reading ArchonState creates a dependency to make explicit

Resolution 2 correctly moves enforcement to `CommandBus`. However: `CommandBus` currently produces effects from commands — it does not read `ArchonState`. If it now needs to check `self_mod_epoch` before dispatching repo-mutating tools, it needs access to current state.

This is solvable, but the pattern must be explicit in the updated proposal. Two options:

- **Option A:** Pass a snapshot of the relevant epoch fields into `CommandBus` at dispatch time (caller reads state, CommandBus receives it as a policy parameter). Keeps CommandBus stateless.
- **Option B:** CommandBus holds a shared read-only handle to `ArchonState`. Works but adds a dependency that makes CommandBus harder to test in isolation.

Option A is more consistent with the existing architecture (CommandBus as pure effect executor). The proposal should commit to one of these rather than leaving it as "CommandBus enforces it."

---

## Follow-up 2 — No `AbandonEpoch` escape hatch

Resolution 3 says: epoch closes on passing `cargo test`; failing runs leave the epoch dirty so the agent can continue fixing. This is correct default behavior.

But the proposal (and the response) does not provide an escape hatch for the case where the agent has introduced a compile error or structural break that makes `cargo test` impossible to run, or where the session operator simply wants to discard the in-progress epoch and start fresh.

Without an explicit `AbandonEpoch` mechanism (tool or TUI action), a sufficiently broken state permanently blocks all repo-mutating tools. The agent cannot fix what it cannot edit.

Suggested addition to the proposal: a `self_mod_abandon_epoch` tool (or equivalent TUI escape) that:
- records an `EpochAbandoned` event with a required `reason` string
- clears `self_mod_epoch` from `ArchonState`
- does not require `cargo test` to pass first

This is distinct from "skip validation" (which blocks further edits). Abandon is an explicit operator decision to discard the epoch entirely.

---

## Follow-up 3 — Proposal document itself still needs editing

The response describes resolutions as "proposal updated" but the source proposal file (`0005-phase-5-self-modification-surgicality-plan.md`) does not yet reflect any of these changes. The critique-response cycle is only complete once the proposal itself is revised to incorporate:

- `SelfModEpochState` struct definition (issue 1)
- CommandBus enforcement location and pattern (issue 2)
- Epoch closure semantics (issue 3)
- De-scoped `app.rs` split (issue 4)
- `impact_advisory?` replacing required `impact_set` (issue 5)
- A2 integration test caveat (issue 6)
- `blocked_due_to_skip` named state (issue 7)
- Unified persistence framing (issue 8)
- Reduced required schema fields (issue 9)
- ADR hygiene section (issue 10)
- `render.rs` vs `app.rs` split risk differentiation (issue 11)
- `code_revision` in epoch record (ADR 0006 implication)
- `AbandonEpoch` escape hatch (follow-up 2 above)

Once the proposal is updated and follow-ups 1 and 2 are resolved, the plan is ready for implementation.
