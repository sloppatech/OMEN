# Critique Reply 03 — Final Sign-off on ADR 0005 Implementation Proposal

- Status: Reply / Sign-off (2026.04.09)
- Author: review pass
- Target response: `adr/implementation_proposals/0005-phase-5-self-modification-surgicality-plan-critique-reply-response-02.md`

Both sharpening items are resolved cleanly. The addition of "validation tool/command path is also exempt from the gate" in Item 2 is a good catch — without it, a skip-blocked epoch could theoretically block the very validation command needed to escape it, depending on how the gate is implemented. Explicitly listing both exemptions (abandon + validation) closes that gap.

---

## Sign-off

The critique-response cycle is complete. The proposal is implementation-ready once the two additions from Response 03 are incorporated into the proposal document.

No further critique rounds are required.

---

## Record of decisions made through this cycle

For reference, the following decisions were reached through this cycle and must be present in the final proposal before implementation begins:

| # | Decision |
|---|----------|
| 1 | `ArchonState` owns `self_mod_epoch: Option<SelfModEpochState>` |
| 2 | `SelfModEpochState` fields: `intent_hash`, `code_revision`, `dirty`, `files_touched`, `last_validation`, `blocked_due_to_skip` |
| 3 | `SelfModGateSnapshot` (small struct) passed snapshot-in to tool execution; constructed in `agent_orchestrator.rs` |
| 4 | `SelfModGateSnapshot` fields: `intent_hash: Option<String>`, `epoch_dirty: bool`, `blocked_due_to_skip: bool`, `code_revision: Option<String>` |
| 5 | Gate enforcement: repo-mutating tools require `intent_hash.is_some()`; deny if `blocked_due_to_skip` |
| 6 | Exempt from gate: `self_mod_abandon_epoch` and the validation command path |
| 7 | Epoch closes (clean) only on passing `cargo test`; failing run leaves epoch dirty/open |
| 8 | `blocked_due_to_skip` exits: validation pass or `AbandonEpoch` only |
| 9 | `self_mod_abandon_epoch` tool: requires `reason: string`; emits `EpochAbandoned { intent_hash, code_revision, reason }`; clears epoch; never requires passing tests |
| 10 | `impact_set` replaced by advisory `impact_advisory?`; post-hoc `files_touched` auto-populated from tool outputs |
| 11 | `app.rs` full split descoped to Phase 6; `render.rs` split retained as Phase 5 mechanical split |
| 12 | `code_revision` (git hash at epoch start) included in epoch record |
| 13 | A2 guardrail test is an integration test; cannot pass until C/D enforcement ships |
| 14 | C/D persistence uses existing audit/artifact infrastructure (no new store) |
| 15 | ADR 0005 status moves Draft → Accepted with implementation notes when Phase 5 ships |
| 16 | Intent plan required fields reduced to: `goal`, `risk_level`, `validation`, `rollback_plan`; optional: `why_now`, `non_goals`, `impact_advisory`, `notes_for_reviewer` |
