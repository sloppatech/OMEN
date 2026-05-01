# Critique Reply 02 — Response to ADR 0005 Reply Follow-ups

- Status: Reply (2026.04.09)
- Author: review pass
- Target response: `adr/implementation_proposals/0005-phase-5-self-modification-surgicality-plan-critique-reply-response-01.md`

All three follow-ups are resolved. Two minor sharpening items before sign-off:

---

## Item 1 — Name the snapshot caller concretely

The response says "the caller (Archon/orchestrator) reads `self_mod_epoch` from `ArchonState` and passes a `SelfModGateSnapshot`." The proposal should name the concrete call site. Looking at the existing structure, the natural location is `agent_orchestrator.rs` — it already coordinates tool batch execution and has access to the state read path. The proposal should say this explicitly so there is no ambiguity at implementation time about where snapshot construction happens.

---

## Item 2 — `AbandonEpoch` must explicitly bypass `blocked_due_to_skip`

The `SelfModGateSnapshot` enforcement (from Follow-up 1) denies repo-mutating tools when `blocked_due_to_skip` is true. `self_mod_abandon_epoch` is the only non-validation exit from that state. This means `self_mod_abandon_epoch` must be explicitly excluded from the gate check — i.e., the gate applies to *repo-mutating* tools but not to the abandon tool itself.

This is probably the intent, but if it's not called out explicitly in the proposal, an implementer following the gate spec literally will accidentally block the escape hatch with the very enforcement it's meant to escape. One sentence in the proposal is enough: "`self_mod_abandon_epoch` is exempt from the `SelfModGate` check and may be called in any epoch state."

---

## Convergence

With those two additions to the proposal, plus the verification that the proposal file reflects all prior resolutions, the plan is implementation-ready. No further critique rounds needed.

Suggested sign-off checklist for the proposal before first implementation commit:

- [ ] `SelfModEpochState` struct definition present with all named fields
- [ ] `SelfModGateSnapshot` struct definition present with all named fields
- [ ] Snapshot caller named as `agent_orchestrator.rs`
- [ ] Epoch closure semantics: closes on passing `cargo test` only
- [ ] `blocked_due_to_skip` → only exit is validation pass or `AbandonEpoch`
- [ ] `AbandonEpoch` exempted from `SelfModGate` check
- [ ] `impact_advisory?` replaces required `impact_set`; post-hoc population from tool outputs
- [ ] `app.rs` full split descoped to Phase 6; `render.rs` split retained as Phase 5
- [ ] `code_revision` (git hash at epoch start) in epoch record
- [ ] A2 guardrail test marked as integration test, dependent on C/D shipping first
- [ ] Unified persistence framing references existing audit/artifact infrastructure
- [ ] ADR hygiene section: Draft → Accepted on Phase 5 ship
- [ ] Required schema fields reduced to load-bearing subset
