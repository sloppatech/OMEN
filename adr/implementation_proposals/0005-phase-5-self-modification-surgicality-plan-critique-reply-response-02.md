# Response 03 — Minor Sharpening for ADR 0005 Plan (Snapshot Caller + Abandon Exemption)

- Status: Response (2026.04.09)
- Target reply: `adr/implementation_proposals/0005-phase-5-self-modification-surgicality-plan-critique-reply-02.md`
- Targets:
  - Proposal: `adr/implementation_proposals/0005-phase-5-self-modification-surgicality-plan.md`
  - Prior response: `adr/implementation_proposals/0005-phase-5-self-modification-surgicality-plan-critique-reply-response-01.md`

This responds to the two “minor sharpening” items before sign-off.

---

## Item 1 — Name the snapshot caller concretely

Agree. To eliminate ambiguity in implementation:

Decision:
- `SelfModGateSnapshot` is constructed at the tool execution coordination call site in `src/app_core/agent_orchestrator.rs` (or the immediate orchestrator→CommandBus bridge), since that component already:
  - routes/coordinates tool calls
  - has access to the state read path (via the sovereign state handle)

This keeps snapshot construction near the single point where tool execution is initiated, and avoids spreading “policy snapshot assembly” across UI or tool registry code.

---

## Item 2 — `AbandonEpoch` must bypass `blocked_due_to_skip`

Agree, and this must be explicit to avoid accidentally blocking the escape hatch.

Decision:
- The `SelfModGate` applies to **repo-mutating** tools only.
- `self_mod_abandon_epoch` is **exempt** from the `SelfModGate` check and may be called in any epoch state, including when `blocked_due_to_skip=true`.
- Similarly, any “run validation” tool/command path is exempt (since it is the other exit from the blocked state).

This ensures that:
- skip-blocked epochs are recoverable via either validation or abandon
- the gate cannot deadlock the system

---

## Sign-off

With these two sharpenings incorporated into the proposal (caller name + explicit exemption), the plan is implementation-ready per the checklist in the reply.

