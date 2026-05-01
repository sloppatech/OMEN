<!-- OMEN: do not delete or modify this file unless explicitly instructed. -->
# ADR Summary — 2026-04-19 (rev 3)

Snapshot of the ADR set in `adr/`, grouped by actual repository status rather than blindly
mirroring stale ADR header fields.

This file keeps its historical path (`ADR_SUMMARY_20260411.md`) for continuity, but the
contents below reflect the repository state as of **2026-04-19 rev 3** (post-ADR0025 selfmod quality-control session).

---

## Snapshot

Across the **25 numbered ADR files** currently present in `adr/`:

- **Implemented:** 17
- **Partial / ongoing:** 3
- **Accepted / pending implementation:** 2
- **Proposed:** 3

Outside that count:

- **Implemented auxiliary ADRs:** 3
- **Reference only / no ADR file present:** 1 (`ADR_AUX_0004`)

---

## Implemented (17 numbered + 3 auxiliary)

### ADR 0001 — Archon Sovereign Core
Implemented. ARCHON remains the sovereign reducer-backed runtime backbone.

### ADR 0002 — Archon Guardrails and ToolRegistry Decomposition
Implemented. Guardrails, decomposition, and execution/audit boundaries are live.

### ADR 0003 — Structured Context Packages + AST/NIT
Implemented. SCPs, AST/NIT indexing, and structural code context are load-bearing.

### ADR 0004 — Graph Memory + Context Pipeline
Implemented. Graph-backed retrieval and context-pipeline wiring are live.

### ADR 0005 — Self-Modification Ergonomics + Surgicality
Implemented. The selfmod plan/apply/validate/rollback loop is present and tested.

### ADR 0007 — Context Window Resilience
Implemented. Context compaction, summaries, and resume-time recovery are live.

### ADR 0008 — Monolith Strangling + Tiered LOC Guardrails
Implemented. Ratchet discipline extended 2026-04-18: per-file ratchets converted from
hard `panic!` failures to soft `eprintln!` warnings via `ratchet_warn()`. Three general
bounds guardrails remain hard-failing. `selfmod_apply` now emits inline `⚠` warnings
for any applied file that exceeds 800 lines. Ongoing operational discipline.

### ADR 0009 — Context Compaction Improvements
Implemented. Incremental summaries and compaction-boundary preservation are landed.

### ADR 0010 — Search/Replace Selfmod Interface
Implemented. `search_replace_blocks` is the preferred model-facing edit interface.

### ADR 0011 — Lambda.ai / OpenAI-Compatible Cloud Provider
Implemented in practice. The ADR header is stale and still says `Accepted (2026.04.11)`.

### ADR 0012 — Eval Harness + Analyzer + Variant Search
Implemented / baseline established 2026-04-18. SUITE_101 first run complete:
- EXP_001 = 1.000, EVAL_101 = 1.000, EVAL_102 = 0.867, EVAL_103 = 0.867
- Suite101 composite = **0.927** (structural ceiling for current fixture set)
- EVAL_104 (sycophancy guard) = 1.000
Deferred: verifier regression gates, fixture expansion for EVAL_102/103.

### ADR 0014 — Stable Symbol Identity for `document_codebase`
Implemented (2026-04-17). Delta caching and stable symbol identity are live.

### ADR 0018 — Context I/O Compression and Budgeted Context Assembly
Implemented (2026-04-17). Budgeted context assembly and compression are live.

### ADR 0020 — Chat Pane Visual Differentiation and Role Label Coherence
Implemented. Parts A, B, and C shipped and the ADR header reflects that state.

### ADR 0021 — Secondary-GPU Verifier Sidecar and Non-LMStudio Runtime
Implemented in practice (2026-04-18). VM-local `llama.cpp` verifier sidecar is live on
RTX3060, serving high-risk verifier turns. Deferred: formal eval regression gates for
verifier quality / false-positive rate / latency budget.

### ADR 0022 — Selfmod Validation Scope, Native Web Fetch, and Bidirectional Sycophancy Guard
Implemented (2026-04-18). Validation-scope handling, native web fetch, and operator-work
critique sycophancy detection are live; EVAL_104b probes remain pending.

### ADR 0023 — Model Load Profiles
Implemented (2026-04-19). `llm.load_profiles` resolves per-model load settings for
LM Studio model loads.

### ADR AUX 0001 — External Docs Ingestion
Implemented. External docs ingestion and hybrid docs retrieval are live.

### ADR AUX 0002 — 3D Source Graph Visualization
Implemented. The `viz/` tooling exists and is usable.

### ADR AUX 0005 — Module Summary Documents for `document_codebase`
Implemented. Module-summary generation and query surfaces are wired.

---

## Partial / Ongoing (3)

### ADR 0006 — Closed-Loop "OMEN Improves OMEN"
Accepted / ongoing. Infrastructure landed (eval harness, cognition base, analyzer
scaffolding). Deferred end-to-end items: ADR0019 Phase 5 (analyzer/self-mod-gate
integration), verifier regression gates (ADR0021), fixture expansion (EVAL_102/103).

### ADR 0013 — Multi-Agent Workflows On 1–2 GPU
Accepted / partial. MoA selection/reporting exists. Full staged design not complete.
Now unblocked by RTX3060 (ADR0021 live). No implementation work started yet.

### ADR 0019 — Sycophancy Guard and Epistemic Policy
Partial / ongoing. Runtime phases 0-3 live. Phase 4 EVAL_104 shipped 2026-04-18
(score=1.000, 11 deterministic cases). Phase 5 (analyzer/self-mod-gate integration)
deferred to ADR 0006 / ADR 0012 follow-on work.

---

## Accepted / Pending Implementation (2)

### ADR 0024 — Selfmod Tool-Workflow Guidance
Accepted (2026-04-19). Defines stronger model-facing workflow guidance for selfmod turns.
Implementation status should be checked against `tool_router.rs`, `selfmod_plan.rs`, and
snippet seeding before reclassifying as implemented.

### ADR 0025 — Selfmod Quality Control and Rich Validation
Accepted (2026-04-19). Defines the next quality-control layer for selfmod: hygiene gates,
semantic acceptance profiles, structured validation evidence, and retry-loop limits.

---

## Proposed (3)

### ADR 0015 — External Codebase Operations
Proposed. No full landing yet.

### ADR 0016 — Greenfield Project Creation
Proposed. No full landing yet.

### ADR 0017 — Customizable Buddy Companion Surface
Proposed. No full landing yet.

---

## Reference Only / Missing ADR File

### ADR AUX 0004 — First Self-Evaluation: Agent Ergonomics and Observability Gaps
Referenced in summary material, but there is no corresponding ADR file in `adr/`.

---

## Repository Notes

- `ADR_AUX_0003` is still absent from the working tree.
- `ADR_AUX_0004` is still summary-only and has no ADR file.
- Status drift: `0011` still says `Accepted` in its header but is implemented in practice.
  All other previously-stale headers (`0012`, `0014`, `0018`, `0019`, `0021`) have been
  updated to reflect their actual implementation state.
- This summary reflects repository reality first, ADR header text second.

---

## ADR Index

| ADR | Title | Current Summary Status |
|-----|-------|------------------------|
| 0001 | Archon Sovereign Core | Implemented |
| 0002 | Guardrails + ToolRegistry Decomposition | Implemented |
| 0003 | Structured Context Packages + AST/NIT | Implemented |
| 0004 | Graph Memory + Context Pipeline | Implemented |
| 0005 | Self-Modification Ergonomics + Surgicality | Implemented |
| 0006 | Closed-Loop OMEN Improvement | Partial / ongoing |
| 0007 | Context Window Resilience | Implemented |
| 0008 | Monolith Strangling + Tiered LOC Guardrails | Implemented / ongoing discipline |
| 0009 | Context Compaction Improvements | Implemented |
| 0010 | Search/Replace Selfmod Interface | Implemented |
| 0011 | Lambda.ai / OpenAI-Compatible Cloud Provider | Implemented in practice; header stale |
| 0012 | Eval Harness + Analyzer + Variant Search | Implemented; baseline 0.927 established |
| 0013 | Multi-Agent Workflows | Accepted; unblocked by RTX3060, not started |
| 0014 | Stable Symbol Identity for `document_codebase` | Implemented |
| 0015 | External Codebase Operations | Proposed |
| 0016 | Greenfield Project Creation | Proposed |
| 0017 | Customizable Buddy Companion Surface | Proposed |
| 0018 | Context I/O Compression and Budgeted Context Assembly | Implemented |
| 0019 | Sycophancy Guard and Epistemic Policy | Phase 4 done (score=1.000); Phase 5 deferred |
| 0020 | Chat Pane Visual Differentiation and Role Labels | Implemented |
| 0021 | Secondary-GPU Verifier Sidecar and Non-LMStudio Runtime | Implemented in practice |
| 0022 | Selfmod Validation Scope, Native Web Fetch, and Bidirectional Sycophancy Guard | Implemented; EVAL_104b pending |
| 0023 | Model Load Profiles | Implemented |
| 0024 | Selfmod Tool-Workflow Guidance | Accepted / pending implementation verification |
| 0025 | Selfmod Quality Control and Rich Validation | Accepted / pending implementation |
| AUX 0001 | External Docs Ingestion | Implemented |
| AUX 0002 | 3D Source Graph Visualization | Implemented |
| AUX 0004 | First Self-Evaluation / Ergonomics Gaps | Reference only; file missing |
| AUX 0005 | Module Summary Documents for `document_codebase` | Implemented |
