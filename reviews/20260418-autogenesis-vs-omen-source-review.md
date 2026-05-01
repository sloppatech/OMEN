# Review: Autogenesis (arXiv 2604.15034) vs. OMEN — Source-Level Comparison

**Paper:** "Autogenesis: A Self-Evolving Agent Protocol" — Wentao Zhang  
**OMEN rev:** commit `2d558f0` (2026-04-18)  
**Reviewer:** Claude Sonnet 4.6 (independent, did not read prior CODEX review)

---

## What Autogenesis Describes

Autogenesis is a cyclical self-improvement protocol for LLM agents. The loop is:

1. Execute tasks, record failures
2. Diagnose which capability is missing
3. Generate a skill implementation for that gap
4. Validate the skill on benchmark tasks
5. Persist the validated skill into the agent's repertoire

"Skills" are portable behaviors — domain techniques, tool-use patterns, reasoning chains, code generation approaches. The unit of self-improvement is the skill, not the source code. The system is evaluated on LeetCode, GPQA, DeepSeekMath, and GAIA. No architectural modifications are needed; the protocol layers on top of an existing foundation model.

---

## Where They Are Similar

### 1. Self-improvement as the primary goal

Both systems exist to have an agent improve itself. This is the shared north star.

In OMEN, the concrete entry point is `selfmod_plan` / `selfmod_apply` in `src/agent/tools/selfmod/`. The agent proposes a `SelfModPlan` (changes_json, validation_json, impact_json) and `selfmod_apply` executes it in a git worktree, runs validation, and commits only on success. In Autogenesis, the equivalent is the Skill Acquisition Engine acquiring and integrating a new skill. Both close a loop: detect gap → generate fix → validate → integrate.

### 2. Validation as a gate before integration

Both treat validation as a hard requirement before a change lands.

OMEN: `selfmod_apply.rs` calls `classify_validation_fallback()` to choose between `cargo test` (production changes) and `cargo build && cargo clippy` (test/eval changes), runs the command inside a worktree, and rolls back on non-zero exit. The plan status transitions `planned → applied | rolled_back`.

Autogenesis: newly acquired skills are tested on benchmark tasks before being integrated into the "persistent knowledge base." A skill that doesn't improve benchmark metrics is rejected.

The mechanism is different (compiler + test suite vs. benchmark score) but the invariant is the same: unvalidated changes don't land.

### 3. Persistent structured memory

Both systems persist learned knowledge across sessions.

OMEN: `src/memory/mod.rs` implements a three-tier model (working / episodic / factual) with project-scoped and global scopes, backed by SQLite or Postgres. The `memory_add` / `memory_search` tools let the agent explicitly store and retrieve. The eval harness (`src/evals/mod.rs`) additionally persists `CognitionLessons` (up to 50, injected up to 8 per turn) derived from past session audit trails.

Autogenesis: acquired skills go into persistent storage that is loaded on future sessions. The paper doesn't specify the storage format or retrieval mechanism — OMEN's implementation is considerably more detailed here.

### 4. Gap detection tied to an evaluation harness

Both have some mechanism for diagnosing weaknesses.

OMEN: `EVAL_101` through `EVAL_105` in `src/evals/mod.rs` test tool call quality, retrieval relevance, code synthesis, sycophancy guard effectiveness, and verifier verdict parsing. The `EpistemicAnalyzer` (Phase 5 of ADR 0019) reads the audit JSONL and generates cognition lessons. This is OMEN's analog of the Capability Assessment Module.

Autogenesis: the Capability Assessment Module evaluates performance across executed tasks and ranks gaps by impact on task success. The mechanism is more autonomous — the agent self-diagnoses — whereas OMEN's evals are explicit, human-specified test cases.

### 5. Tool use as the interface between agent and environment

Both treat tools as the primary interface.

OMEN: `src/agent/tools/` contains 42+ tools organized by category (fs, shell, memory, search, selfmod, web). Tool schemas are JSON Schema. Dispatch is in `registry/dispatch.rs`.

Autogenesis: tool usage and integration capabilities are listed as one of the five skill categories the system develops.

---

## Where They Differ Substantially

### 1. Unit of self-modification: source code vs. skill

This is the deepest structural difference.

**OMEN modifies its own Rust source.** When the agent runs `selfmod_plan`, it emits `ChangeRecord[]` objects — each is a `{path: String, new_content: String, old_hash: String}` — targeting `.rs` files. `selfmod_apply` writes those bytes to disk, runs the compiler, and if it passes, the running binary is rebuilt. On the next run, OMEN literally executes different code. The selfmod_epistemic_guard (`selfmod_epistemic_guard.rs`) exists specifically to protect invariants in this source: it rejects plans that remove `[EPISTEMIC_BASE]` markers, delete epistemic `DomainEvent` variants, or gut the `epistemic_policy` config section.

**Autogenesis modifies its skill set.** A "skill" is a reusable behavior — not bytecode, not a compiled artifact. The agent adds a new prompt technique or tool-use pattern. The foundation model weights are unchanged. The architecture is unchanged. This is lighter-weight and more portable but also less powerful: Autogenesis cannot change its own safety mechanisms, its context management strategy, its eval harness, or its architecture.

OMEN's model carries more risk (a bad selfmod can break the binary) and more reward (it can improve any part of itself, including the self-improvement mechanism itself).

### 2. Epistemic safety infrastructure

**OMEN has it. Autogenesis does not describe anything equivalent.**

OMEN's epistemic system (ADR 0019, fully implemented) has five layers:

- `src/agent/epistemic_classifier.rs`: heuristic regex pattern matching on user input — validates extraordinary claims, detects emotional escalation, authority appeals, crisis framing, and (new in ADR 0022) operator-work-critique requests.
- `src/app_core/epistemic_policy.rs`: translates classifier signals into one of six `PolicyOutcome` variants (Proceed / ProceedWithUncertainty / Challenge / RefuseValidation / ExternalizeVerification / Deescalate), with configurable `challenge_mode` ("off" / "calibrated" / "aggressive").
- `src/app_core/verifier_sidecar.rs`: optional second LLM endpoint (the RTX3060 running `gemma-3-4b-it-Q8_0` via llama.cpp) that approves or rejects the primary model's draft before it is sent, specifically for high-risk epistemic outcomes.
- `src/agent/sentiment.rs`: VADER-inspired compound scorer that detects sycophantic drafts (compound ≥ 0.55) when the user is asking the agent to critique the system it helped build (`OperatorWorkCritique` trigger).
- `src/agent/epistemic_base.rs`: static norms injected into every system prompt when epistemic policy is enabled — explicitly licenses the model to deliver negative assessments.

Autogenesis does not address the problem of an agent that incorrectly assesses its own gaps, acquires a wrong skill that appears to validate, or that is manipulated into acquiring a harmful skill via a misleadingly framed task. For a system that modifies itself, this omission is significant. OMEN treats this as a first-class architectural concern.

### 3. Self-improvement targeting the self-improvement mechanism

OMEN's selfmod can — and does — target `src/evals/mod.rs`, `src/agent/epistemic_classifier.rs`, and `src/agent/tools/selfmod/selfmod_apply.rs`. The circular-validation problem (a new eval test failing because the test itself was just added) was a real production bug that required the `classify_validation_fallback` fix in `selfmod_apply.rs`. This is a consequence of OMEN's self-modification being truly recursive.

Autogenesis acquires skills that help with external benchmarks. There is no indication the system improves its skill-acquisition mechanism, its Capability Assessment Module, or its validation logic. The improvement loop is one level deep.

### 4. Event-driven audit architecture

OMEN has a comprehensive, append-only audit trail built into the core architecture. Every significant event — tool calls, context injection, epistemic decisions, selfmod apply/rollback, verifier verdicts — is a typed `DomainEvent` or `SystemEvent` emitted to the `EventBus` (`src/app_core/bus.rs`) and logged to JSONL by `ArchonManager`. The `EpistemicAnalyzer` (ADR 0006 Phase 5) reads this audit log and generates improvement lessons.

Autogenesis has benchmark-based evaluation but no described audit trail. There is no equivalent of OMEN's per-turn `EpistemicRiskDetected` events or `SelfmodApplyCompleted {validation_strategy, plan_id}` records.

For a self-modifying system, auditability is a safety property. OMEN treats it as such.

### 5. Context management

OMEN has an elaborate `ContextPipeline` (`src/app_core/context_pipeline.rs`): BFS from query-matched symbols via the graph store, per-file line-range slicing to fit token budgets, supplement blocks (repo map, semantic memory, BM25 search, impact analysis), deduplication via `ReadTracker` (SeenSet keyed by content hash + mtime), and automatic summarization at 75% / forced session refresh at 90% context fill.

Autogenesis does not describe context management. For agents operating on large codebases over long sessions, this is a practical differentiator that the paper does not engage with.

### 6. Architecture concreteness

OMEN is a shipped, compiled Rust application (~30k LOC). The components described in ADRs have line-number-traceable implementations. Benchmarks (EVAL_101–105) are defined in code, not prose.

Autogenesis is a research protocol paper. The components (Capability Assessment Module, Skill Acquisition Engine, Integration System) are conceptual. The evaluation uses third-party benchmarks (LeetCode, GPQA, GAIA), which measure general capability rather than introspective self-improvement quality.

### 7. Locality principle

OMEN is explicitly local-first: local LLM (LM Studio / llama.cpp), local storage (SQLite or self-hosted Postgres), local vector DB (Qdrant), local code indexer (Tree-sitter). The `restrict_to_cwd` security config and the jina-reader removal (ADR 0022 D2) are both expressions of this principle.

Autogenesis benchmarks imply cloud-hosted frontier model access. There is no expressed preference for local execution.

---

## Summary Table

| Dimension | Autogenesis | OMEN |
|---|---|---|
| Unit of self-modification | Skills (behaviors, patterns) | Source code (Rust files) |
| Modification depth | One level (skills) | Recursive (can modify selfmod itself) |
| Validation mechanism | Benchmark score improvement | Compiler + test suite (cargo) |
| Epistemic safety | Not addressed | 5-layer system (classifier → policy → verifier → sentiment → base norms) |
| Audit trail | Not described | Typed JSONL events, append-only, per-turn |
| Memory | Persistent skill store (unspecified) | Three-tier (working/episodic/factual), SQLite/Postgres, Qdrant optional |
| Context management | Not addressed | Full SCP pipeline, token budgets, BFS graph traversal, dedup |
| Gap detection | Autonomous self-diagnosis | Explicit eval harness (EVAL_101–105) + analyzer |
| Multi-agent | Not described | Verifier sidecar (separate GPU/model), MoA selfmod candidates |
| Locality | Cloud-oriented | Local-first by design |
| Deployment | Research protocol | Shipped application (TUI, config, full persistence) |

---

## Assessment

Autogenesis and OMEN share the same motivating goal — an agent that improves itself — but operate at different layers and with different safety philosophies.

Autogenesis is wider in scope (domain skill acquisition across math, code, reasoning) but shallower in implementation: skill-level improvement without source modification, no epistemic safety, no audit trail, no context management, and no described mechanism for improving the improvement loop itself.

OMEN is narrower in stated scope (a coding agent harness) but deeper: source-level self-modification that can target any component including the self-improvement mechanism itself, a multi-layer epistemic safety system with a live verifier sidecar, a comprehensive audit architecture that feeds back into lesson generation, and a local-first deployment model with full persistence.

The key risk Autogenesis doesn't address — and OMEN has implemented architectural countermeasures for — is: what prevents the self-improvement loop from reinforcing the wrong things? OMEN's answer is ADR 0019 (epistemic policy + sycophancy guard + verifier) and the selfmod_epistemic_guard invariant-preservation gates. Autogenesis's answer, as described in the paper, is: benchmark validation. Benchmark validation is necessary but not sufficient for a system that also modifies its own reasoning about benchmarks.

The approaches are complementary rather than competing. Autogenesis's skill-acquisition framing could augment OMEN's memory system (skills as a fourth memory tier alongside episodic/factual/working). OMEN's epistemic safety architecture and audit infrastructure would strengthen Autogenesis's self-improvement loop significantly.
