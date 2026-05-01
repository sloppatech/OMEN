# Code Review Follow-up: ADR 0013 MoA `selfmod_plan` Candidate Selection

Covers: `src/app_core/multi_agent/moa_selfmod.rs`, `src/app_core/agent_orchestrator.rs`,
`src/app_core/events.rs`, `src/app_core/archon.rs`, `src/app_core/health_logs.rs`,
`src/app_core/interfaces.rs`, `src/app/moa.rs`, `src/ui/render/overlays/health.rs`  
ADR: `adr/0013-multi-agent-workflows-on-1-2-gpu.md`  
Reviewed by: Claude Code findings, closure verified in follow-up  
Status: **Resolved (2026-04-13)**

---

## Summary

The five concrete implementation issues raised in the MoA follow-up review are now closed. The
selector has a real audit trail, the candidate prompt is injected in a role-safe way, per-request
sampling avoids shared-client temperature mutation, mixed units were removed from the size
heuristic, the unused selection report is now consumed by the event/audit/UI path, and the
default `candidate_selection` is now aligned with the patch-scoring standard (`first_passing`).

---

## Closed Findings

### Issue 1 — High: no MoA audit trail

**Status:** Closed

`MoaSelectionReport` is no longer discarded. The orchestrator emits
`SystemEvent::MoaSelectionCompleted { report }`, ARCHON persists the structured report into the
`selfmod` audit stream, and the Health surface renders the latest selection summary. This meets
ADR 0001's audit-first requirement substantially better than the earlier `_sel` discard path.

### Issue 2 — Medium: late `system` message injection

**Status:** Closed

The candidate constraint prompt is no longer appended as a late `system` message. It is now
injected as a `user` message for the candidate-generation turn, which is a safer and more
portable mid-conversation control surface for OpenAI-compatible backends.

### Issue 3 — Medium: shared temperature mutation / TOCTOU smell

**Status:** Closed

MoA no longer mutates shared client configuration between requests. Candidate generation uses
`chat_complete_with_sampling(...)` so temperature is request-local. The previous design fragility
around concurrent readers observing the wrong temperature is removed for providers that implement
the override explicitly.

### Issue 4 — Low: mixed units in `estimate_change_size`

**Status:** Closed

The selector now compares line-based estimates across all supported patch formats instead of
mixing line counts for diffs with character counts for `new_content` or search/replace payloads.
The heuristic is still crude, but it is at least internally consistent.

### Issue 5 — Low: `_sel` named-but-unused

**Status:** Closed

The selection report is now used, not parked behind an underscore-prefixed binding. It flows into
the event log, structured audit entry, and Health summary path.

---

## Additional Improvements Beyond the Original Five

- The selector now exposes only the `selfmod_plan` schema during MoA candidate generation.
- Responses that emit anything other than exactly one tool call are rejected and counted under
  `invalid_tool_count`.
- Candidate outcomes now retain actual tool-call payloads in the report, which materially improves
  post-hoc inspection compared with metadata-only discard counters.
- Structured event serialization now preserves payloads instead of collapsing `AppEvent` to a
  `Debug` string before audit persistence.

---

## Standards Alignment

### `first_passing` is now the shipped default

**Status:** Closed

The previous standards mismatch has been resolved in favor of the existing review standard:

- `src/config.rs` now defaults `selfmod.candidate_selection` to `first_passing`.
- `min_diff_passing` remains available as an explicit opt-in mode.
- ADR / summary text was updated so repo documentation no longer describes the old default.

The broader critique of line-count heuristics still stands for review purposes, but it is no
longer the shipped default behavior.

---

## Action Items

| # | Area | Issue | Priority | Status |
|---|------|-------|----------|--------|
| 1 | Audit/event path | Emit and persist MoA selection report | High | Closed |
| 2 | Candidate prompting | Remove late `system` injection fragility | Medium | Closed |
| 3 | LLM request handling | Remove shared temperature mutation | Medium | Closed |
| 4 | Patch-size heuristic | Normalize units across formats | Low | Closed |
| 5 | Orchestrator/reporting | Consume selection report instead of discarding it | Low | Closed |
| 6 | Standards alignment | Resolve default-selection policy mismatch | Medium | Closed |
