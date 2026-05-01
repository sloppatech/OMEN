<!-- OMEN: do not delete or modify this file unless explicitly instructed. -->
# ADR 0006: ASI-EVOLVE Implications — Closed-Loop “OMEN Improves OMEN” (Eval + Analyzer + Cognition Base)

- Status: Implemented / ongoing (2026-04-18) — Phase 5 analyzer + lesson persistence loop landed; verifier regression gates and fixture expansion remain open
- Owners: repo maintainers
- Related:
  - ADR 0001 (Sovereign core)
  - ADR 0002 (Guardrails + ToolRegistry decomposition)
  - ADR 0003 (SCP + AST(NIT))
  - ADR 0004 (Graph memory + context pipeline)
  - ADR AUX 0001 (External docs ingestion + embedding)
  - ADR 0012 (Eval harness + analyzer + variant search spec)
- External reference:
  - ASI-Evolve: AI Accelerates AI (arXiv:2603.29640, 2026-03-31): https://arxiv.org/abs/2603.29640

## Current priority note (2026-04-18)

The verifier / epistemic-policy runtime path is now live enough that the main deferred work has shifted back to this ADR family:

- ADR 0019 Phases 4-5 remain open
- ADR 0021 deferred eval/tuning work remains open

Accordingly, the next implementation tranche should focus on the closed-loop substrate described here:

- replayable eval coverage
- analyzer summaries and reusable lessons
- cognition-base ingestion of stable findings
- guarded improvement loops driven by measured outcomes rather than ad-hoc judgment

## Context

Agentic systems are strong at well-scoped tasks with rapid feedback, but they often degrade on:

- costly, long-horizon work
- weak or noisy supervision signals
- multi-step iteration where “what we learned” is not persistently captured

ASI-EVOLVE proposes a closed-loop “AI-for-AI” research framework that repeatedly cycles through:

> learn → design → experiment → analyze

Two components are emphasized:

1. a **cognition base**: accumulated human priors injected each iteration
2. a dedicated **analyzer**: distills experimental outcomes into reusable insights for future iterations

OMEN’s architecture (ARCHON) is already aligned with several prerequisites for closed-loop iteration:

- sovereign state + explicit side effects (CommandBus, ports/adapters)
- event/audit-first operation (replayability, post-hoc debugging)
- deterministic preprocessing surfaces (SCPs, graph memory) and tool schemas

However, OMEN currently lacks a first-class “improvement loop” substrate:

- no explicit evaluation harness that turns outcomes into stable scores
- no persistent analyzer output that compounds across runs
- no formal “cognition base” beyond human-written ADRs and scattered docs

## Decision

We will treat “**OMEN improves OMEN**” as a first-class workflow and evolve OMEN toward a closed-loop iteration system inspired by ASI-EVOLVE.

This ADR does **not** mandate full evolutionary search immediately; it commits to the enabling substrate:

### 1) Standardize a small set of OMEN evals (“experiments”)

Define repeatable, automatable evaluations for core workflows. Initial candidates:

- **Docs retrieval quality**: semantic hit rate, precision@k, and “time-to-first-useful-hit”
- **Tool reliability**: tool call success rate, error taxonomy, retries, and latency
- **Self-modification safety**: patch acceptance rate gated by tests, regression frequency
- **Resource efficiency**: GPU utilization during embedding, throughput (chunks/sec), backpressure behavior

Evals must be:

- replayable (inputs + config snapshot + code revision)
- auditable (inputs, outputs, scores stored as artifacts)
- comparable (stable scoring function and versioned metrics)

### 2) Add a dedicated Analyzer role (distill outcomes into reusable guidance)

Introduce an analyzer pass for long-running jobs and evals that produces:

- concise summary of what happened (counts, timings, failures, first error)
- root-cause hypotheses for failures
- actionable next-step suggestions (config changes, concurrency knobs, retries)
- “what to remember” entries suitable for the cognition base (short, stable facts)

Analyzer output should be persisted (log + structured artifact) and visible in the TUI Health overlay.

### 3) Formalize the Cognition Base as versioned, retrievable priors

Treat ADRs, tool schemas, and guardrail tests as the “human priors” that must be:

- versioned and discoverable
- injected deterministically into agent reasoning when relevant (via SCP/context pipeline)
- updated only via explicit, auditable changes (ADR updates, config changes, tests)

### 4) Enable population-style search as an extension (future)

Once evals + analyzer + cognition base exist, OMEN can run bounded “variant trials”:

- try N parameter variants (chunk size, embed concurrency, filters, prompts)
- score each variant via evals
- keep best-performing settings (or propose changes) with analyzer justification

This aligns naturally with OMEN’s existing `llm.aux_hosts` (parallelism) and ARCHON audit log (comparability).

## Non-goals (for this ADR)

- Full autonomous model/data/architecture research loops (ASI-EVOLVE scale) inside OMEN
- Unbounded self-modification without test/guardrail gating
- Optimization of leaderboard-style metrics without human-aligned success criteria

## Success criteria

- OMEN improvements are driven by measurable evals rather than ad-hoc perception.
- Long runs (docs ingest, indexing, embedding) produce analyzer summaries that are reusable across sessions.
- “What OMEN knows about OMEN” is easy to retrieve and stays consistent with code + tests.
- Iteration becomes safer: regressions decrease, and failures become easier to diagnose and reproduce.

## Risks / Notes

- Metric gaming: optimizing the score without improving user value.
- Evaluation drift: changing scoring functions breaks comparability unless versioned.
- Over-automation: autonomy must remain gated by guardrails (tests, tool policies, audit).

## Implementation Notes (rolling)

### Observed failure modes from live SML sessions (Qwen3.5-35b-a3b, Devstral-small-2)

Two distinct failure classes were identified across multiple benchmark runs of the
"Require Confirm / Restrict to CWD dynamic toggle" task:

**Class A — Wrong struct/field name hallucination (Qwen3.5-35b-a3b)**
Model generated diffs referencing `impl MenuSystem` (struct is `impl MenuBar`) and
`self.menu` (field is `self.menu_bar`). Hunk matching failed every time. Root cause:
MoE model with ~3.5B active parameters at inference; insufficient code structure
retention across file context. 3 apply attempts, all rolled back.

**Class B — Diff boundary / brace miscounting (Devstral-small-2)**
Model correctly identified the insertion point and generated semantically correct Rust
code, but the unified diff repeatedly dropped the closing `}` of the last added method.
The hunk ends at the `impl MenuBar` closing brace (a natural boundary), and the model
conflated it with the method's own closing brace. Result: `error: expected '{', found
keyword 'pub'` on first attempt; subsequent attempts caught by diff validator as
`unexpected hunk line "}"`. 5+ selfmod_plan attempts without a clean apply.

**Class C — Premature task-completion (Devstral-small-2, prior session)**
Model found an existing dynamic toggle implementation in `render.rs`
(`draw_security_settings` popup) and declared the task complete without distinguishing
the Security Settings overlay from the top menu bar labels. Correct code, wrong surface.

**Class D — Null-op diff / invisible under-validation**
Model produced a plan that resulted in no effective content change (or an irrelevant surface),
`cargo test` passed, and the model declared success. Root cause: the validation harness
proves non-regression, not completion, unless post-conditions are encoded in tests.

**Class E — Diff boundary / multi-hunk mismatch / snippet clobbering**
Model produced a correct unified diff but also provided an incomplete `new_content` snippet;
plan application used the snippet and catastrophically replaced the full file. Root cause:
ambiguous tool precedence + brittle diff generation across large files/multiple hunks.

### Improvements made

- **`selfmod_apply` diagnostic feedback** (2026-04-10): on rollback, compiler/test diagnostics
  (including ` --> file:line:col` pointers) are surfaced directly to the model. Optional
  `include_warnings` parameter added.
- **Isolated validation via git worktree + cleanup** (2026-04-10): `selfmod_apply` supports
  `strategy=git_worktree` (clean-repo required) and `selfmod_cleanup` prunes accumulated worktrees.
- **Cognition base injection** (2026-04-10): ADR summaries + tool signatures are injected
  deterministically into the system prompt each rebuild to reduce “forgotten structure” failures.
- **Unified diff precedence** (2026-04-10): when both `unified_diff` and `new_content` are provided,
  `unified_diff` is authoritative (prevents snippet clobbering).
- **Plan-time no-op + brace rejection** (2026-04-11): `selfmod_plan` rejects no-op edits and
  rejects Rust outputs with unbalanced braces before running validation (cheaply catches common
  diff-boundary errors).

### Remaining gaps that motivate ADR 0006 work

Implementation of the deferred items is consolidated into ADR 0012 (Eval harness + Analyzer + Variant search).

### Relationship to Autogenesis Protocol (AGP) — convergent design note (2026-04-19)

arXiv 2604.15034 (Zhang, April 2026) independently describes a self-evolving agent loop ("Autogenesis Protocol") with the same structure as this ADR. The designs are contemporaneous and convergent — OMEN is not derived from the paper.

**Component mapping:**

| AGP Component | OMEN Implementation |
|---|---|
| Capability Assessment Module | EVAL_101–105 + `EpistemicAnalyzer` reading audit JSONL → cognition lessons |
| Skill Acquisition Engine | `selfmod_plan` → `SelfModPlan{changes_json, validation_json}` |
| Integration System | `selfmod_apply` + git worktree + `cargo` validation + rollback on failure |
| Evaluation Framework | eval harness + cognition lessons (max 50 stored, 8 injected/turn) |
| Persistent skill store | memory system (episodic/factual, SQLite) + cognition lessons |

**Where OMEN goes further:**

1. **Unit of modification.** AGP acquires behavioral skills (prompt patterns, reasoning techniques). OMEN modifies its own `.rs` source files and recompiles. This makes the loop *recursive*: OMEN can improve `selfmod_apply.rs` and `evals/mod.rs` — the improvement mechanism itself. AGP cannot do this.
2. **Safety layer.** AGP's only integration gate is benchmark score improvement. OMEN adds a 5-layer epistemic system (ADR 0019) on top because source-level self-modification is dangerous enough to require an independent correctness gate — one that cannot be bypassed by the agent gaming its own metrics.
3. **Recursion depth.** OMEN's improvement loop can target the loop itself. The circular-validation bug (`selfmod_apply` running `cargo test` against a newly added failing test) was a direct consequence of this recursion and required `classify_validation_fallback()` in `selfmod_apply.rs` to resolve.

**Gap vs. AGP:**

AGP's Capability Assessment Module is *autonomous*: the agent self-diagnoses capability gaps without human-specified test cases. OMEN's gap detection is still human-specified: EVAL_101–105 are hardcoded definitions. The `EpistemicAnalyzer` is *reactive* (reads past sessions and generates lessons) rather than *proactive* (predicts future gaps from task failure patterns). Closing this gap — having OMEN autonomously identify and specify new eval cases — is a future work item for this ADR family.
ADR 0006 remains the conceptual motivation and direction; ADR 0012 is the decision-complete v1 spec for execution.
