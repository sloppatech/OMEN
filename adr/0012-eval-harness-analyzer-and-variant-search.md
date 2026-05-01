<!-- OMEN: do not delete or modify this file unless explicitly instructed. -->
# ADR 0012: Eval Harness + Analyzer + Variant Search (Closed-Loop v1 Spec)

- Status: Implemented / baseline established (2026-04-18) — SUITE_101 first run complete; deferred items are verifier regression gates + anti-sycophancy evals
- Owners: repo maintainers
- Consolidates deferred items from:
  - ADR 0006 (ASI-EVOLVE closed-loop)
- Related:
  - ADR 0001 (Sovereign core / audit-first)
  - ADR 0005 (Self-modification guardrails + artifacts)
  - ADR 0007 (Context resilience / health overlay)
  - EXP 001 (Menu Toggle Benchmark)

## Current priority note (2026-04-18)

SUITE_101_general_closed_loop first run complete (commit c4e3a08):

| Eval | Score | Notes |
|---|---|---|
| EXP_001 menu toggle | 1.000 | — |
| EVAL_101 tool call quality | 1.000 | — |
| EVAL_102 docs retrieval relevance | 0.867 | precision_at_3=0.333 is structural (sparse fixture corpus, weight 0.20); ceiling with current fixtures |
| EVAL_103 code synthesis correctness | 0.867 | compile/test rates 0.333 are structural (broken-case correctly fails, weight 0.10 each); ceiling with current fixtures |
| **SUITE_101 aggregate** | **0.927** | Trend: insufficient_history (need 5 samples) |

0.927 is the effective ceiling for the current fixture set. Scores will only move when fixture cases are expanded or eval weights rebalanced. Not a regression target.

Remaining deferred work:

- anti-sycophancy eval suites and audit-trace completeness checks (ADR 0019 Phases 4-5)
- verifier-quality / latency / false-positive regression gates (ADR 0021 deferred)
- analyzer outputs that turn eval runs into reusable next-step guidance and stable memory

## Summary

Define a **decision-complete** v1 spec for OMEN’s closed-loop improvement substrate:

1) a **headless eval harness** that runs repeatable evals and writes comparable artifacts
2) a dedicated **analyzer pass** that distills outcomes into reusable insights + “what to remember”
3) a bounded **population-style variant search** that tries parameter variants, scores via evals, and selects winners with analyzer justification

This ADR is about interfaces, artifacts, and wiring contracts. It does not require “full evolution”
or any unbounded self-modification.

## Decision

### A) Eval harness baseline (headless, replayable, auditable)

#### A1. Eval catalog (v1)

The harness MUST support at least these eval IDs:

- `EXP_001_menu_toggle` — based on `experiments/EXP_001_menu_toggle_benchmark.md`

The harness MAY add more eval IDs later (docs retrieval, tool reliability, resource efficiency),
but v1 is anchored on EXP_001 so implementation has a single concrete target.

#### A2. Required replay inputs (v1 contract)

Every eval run MUST record:

- `eval_id` (string)
- `run_id` (string, unique; recommended: timestamp + short random suffix)
- `started_at_rfc3339`, `finished_at_rfc3339`
- `code_revision` (string; git SHA if available, else “unknown”)
- `cwd_canonical` (string)
- `model_id` (string, from config)
- `config_snapshot` (the effective `omen.yaml` content rendered to YAML/JSON text)
- `notes` (string; optional freeform)

#### A3. Output artifacts (v1 contract)

Each eval run MUST write a single JSON artifact:

- Location: `./.omen/evals/<eval_id>/<run_id>/result.json`
- Schema (minimum required fields):
  - `version`: `"1"`
  - `eval_id`, `run_id`
  - `passed`: boolean
  - `score`: number (higher is better; 0 is allowed)
  - `metrics`: object (flat, numeric values preferred)
  - `failures`: array of strings (empty when passed)
  - `artifacts`: object of `{ name: relative_path }` for any additional files

Additionally, if the eval produces logs, they MUST live in the same run directory and be listed under `artifacts`.

#### A4. Comparability and versioning

- The harness MUST treat scoring as **versioned**: add `scoring_version` (string) inside `result.json`.
- Any change to scoring semantics MUST bump `scoring_version` for that `eval_id`.

### B) Analyzer role + Health overlay wiring (structured outcomes)

#### B1. Analyzer inputs (v1 contract)

For a given eval run directory, the analyzer MUST consume:

- `result.json` (required)
- optional auxiliary artifacts referenced in `result.json.artifacts` (best-effort)

The analyzer MUST NOT require network access.

#### B2. Analyzer outputs (v1 contract)

The analyzer MUST emit:

- `analysis.json` at `./.omen/evals/<eval_id>/<run_id>/analysis.json`
- Minimum schema:
  - `version`: `"1"`
  - `eval_id`, `run_id`
  - `summary`: string (<= ~20 lines; meant for the Health overlay)
  - `root_causes`: array of strings (may be empty)
  - `next_steps`: array of strings (actionable)
  - `remember`: array of strings (short facts suitable for cognition base ingestion)

#### B3. Health overlay integration (v1 contract)

The TUI Health overlay MUST be able to show “latest eval run” status without reading arbitrary directories:

- A single pointer file MUST exist at: `./.omen/evals/latest.json`
- Contents:
  - `eval_id`, `run_id`
  - `result_path` (relative path to `result.json`)
  - `analysis_path` (relative path to `analysis.json`, if present)
  - `updated_at_rfc3339`

If `latest.json` is missing or invalid, the UI should show “Evals: (none)”.

### C) Population-style variant search (bounded trials, eval-scored)

#### C1. Variant definition (v1)

Variant search runs a bounded set of trials where each trial is:

- a base config snapshot
- a set of overrides (a map of dot-path keys to scalar values, e.g. `docs.chunk_chars=1200`)

Variants MUST be recorded as part of each trial’s `result.json` under:

- `variant`: object `{ "overrides": { ... } }`

#### C2. Execution and bounds (v1)

- Max trials per invocation: configurable, default 8.
- Concurrency: configurable, default 1 (determinism-first).
- Stopping rule: stop early if a trial reaches `passed=true` AND `score >= target_score` (configurable threshold).

#### C3. Selection (v1)

- Winner is the trial with the highest `score` among `passed=true` runs.
- If no run passes, winner is undefined; the analyzer MUST output next steps.
- Variant search MUST write a `search.json` summary artifact at:
  - `./.omen/evals/search/<run_id>/search.json`
  - Includes: all trial run_ids, their scores, and the selected winner (if any).

## Non-goals (v1)

- Unbounded evolutionary search
- Auto-merging self-modification changes based on score alone
- Network-dependent evaluation inputs

## Success criteria

- Running `EXP_001_menu_toggle` via the harness produces `result.json` under `./.omen/evals/...`
- Analyzer produces `analysis.json` and updates `./.omen/evals/latest.json`
- Health overlay can display the latest eval summary and link to its artifacts
- Variant search can run a bounded set of overrides and select a best-scoring configuration

## Implemented (partial, updated 2026-04-14)

### Present in code

- `omen eval list` / `omen eval run EXP_001_menu_toggle [--strict] [--analyze]`
- `omen eval analyze <eval_id> <run_id>`
- File artifacts under `./.omen/evals/…` plus `./.omen/evals/latest.json`
- `result.json` includes the required replay baseline fields:
  - `eval_id`, `run_id`, timestamps, `code_revision`, `cwd_canonical`, `model_id`,
    `config_snapshot`, `passed`, `score`, `metrics`, `failures`
- `scoring_version` is present in `result.json`
- `analysis.json` is emitted when `--analyze` is requested
- Health overlay summary shows latest eval status (cached; refresh invalidates)
- Non-blocking test hook: eval can be enforced with `OMEN_STRICT_EVALS=1` without blocking
  progress by default
- `omen eval run` supports `--notes` and records it into `result.json`
- `result.json.artifacts` is non-empty in practice (always emits `run.log`, `stdout.log`, `stderr.log`; includes `analysis.json` when present)
- Health overlay shows `result.json` / `analysis.json` paths from `latest.json`
- `omen eval search <eval_id> <variants_file> [--max-trials N] [--target-score X]` writes `./.omen/evals/search/<run_id>/search.json` and records trial overrides into `result.json.variant.overrides`

### Not yet complete against this ADR

#### A) Eval harness baseline

- `artifacts` is populated, but v1 still lacks richer auxiliary logs (stdout/stderr capture) for more complex evals

#### B) Analyzer role + Health overlay wiring

- the analyzer is still heuristic, but it is now rerunnable as an artifact-driven pass over a run directory
- the Health overlay provides direct “open” affordances for `result.json` / `analysis.json` and key run logs (opens them in the Artifacts pane)

#### C) Variant search

- implemented, but currently determinism-first (concurrency effectively capped at 1)

## Practical evaluation model for self-modification (v1)

This ADR is the answer to the question: **how do we evaluate a self-modifying system without
lying to ourselves?**

The rule is:

1. **Do not score the selfmod patch directly.**
   - Score the observable post-change behavior.
2. **Make evals replayable and artifact-first.**
   - Every claim must reduce to files on disk, not only terminal output.
3. **Separate execution from diagnosis.**
   - The harness determines pass/fail/score.
   - The analyzer explains why.
4. **Bound search.**
   - OMEN is allowed to try alternatives, but only within explicit limits.

That means the correct unit of evaluation is:

- config snapshot + code revision + eval definition
- produces result artifact(s)
- optionally produces analyzer artifact(s)
- may participate in a bounded search run

For self-modification specifically, the first practical evals should stay **behavioral and narrow**:

- UI invariants
- tool-routing invariants
- output-schema invariants
- targeted regression checks
- edit-task-specific pass/fail contracts

This avoids the trap of trying to evaluate “general intelligence” when the actual need is:
**did the change improve the intended behavior without breaking nearby guarantees?**

## Implementation order to finish ADR 0012

### Phase 1 — finish the artifact contract

Required:

- add `--notes` to `omen eval run`
- ensure `result.json.artifacts` is always populated when auxiliary files exist
- normalize `latest.json` paths relative to repo root or eval root consistently
- include a short random suffix in `run_id`

Exit condition:

- the eval artifact contract in A1–A4 is fully met for `EXP_001_menu_toggle`

### Phase 2 — make the analyzer a real pass

Required:

- refactor analyzer entrypoint to consume a run directory, not only in-memory `EvalResult`
- load `result.json` from disk and best-effort inspect listed auxiliary artifacts
- keep the minimum output schema from B2 unchanged
- make analyzer rerunnable after the fact, independent of the original eval invocation

Recommended CLI:

- `omen eval analyze <eval_id> <run_id>`

Exit condition:

- a run can be analyzed after the fact and reproduces `analysis.json` deterministically enough for
  practical use

### Phase 3 — complete Health overlay wiring

Required:

- show artifact paths or at least a resolvable run directory in the Health overlay
- continue to use `./.omen/evals/latest.json` as the only UI pointer file
- display “Evals: (none)” cleanly when pointer/artifacts are missing or invalid

Exit condition:

- the overlay surfaces both summary and where to inspect the run artifacts

### Phase 4 — implement bounded variant search

Required:

- introduce a search invocation that accepts:
  - eval ID
  - base config snapshot
  - bounded list of dot-path overrides
  - `max_trials`
  - `concurrency`
  - `target_score`
- each trial writes its own ordinary eval run directory
- each trial records `variant.overrides`
- search writes `./.omen/evals/search/<run_id>/search.json`
- winner selection follows C3 exactly

Recommended constraint:

- keep default concurrency at `1` until artifact stability is proven

Exit condition:

- OMEN can run a small, deterministic parameter sweep and select a winner from eval results alone

### Phase 5 — add more than one useful eval

ADR 0012 can technically be completed with only `EXP_001_menu_toggle`, but it will not be very
useful unless there is more than one behavioral target.

## Critical Gaps in Current Implementation (v2.0)

### Gap Analysis: Only One Eval Type Implemented

**Current State:**
- ✅ `EXP_001_menu_toggle` - UI invariant testing (binary pass/fail)
- ❌ Zero tool-call quality evaluations
- ❌ Zero documentation retrieval relevance tests  
- ❌ Zero code synthesis correctness checks
- ❌ No quantitative metrics beyond binary invariants

**Impact:**
The eval catalog is **too thin to prove self-improvement**. Without multi-dimensional evaluation:
1. Cannot detect when self-modification improves tool-use efficiency
2. Cannot measure documentation retrieval accuracy degradation/improvement
3. Cannot validate code generation quality changes
4. No baseline for quantitative improvement tracking
5. Self-modification decisions remain heuristic, not evidence-based

### Gap 1: Missing Tool-Call Quality Evaluation (EXP_002)

**What it tests:** Whether OMEN's tool selections are appropriate and efficient for given tasks.

**Required metrics:**
```rust
struct ToolCallQualityMetrics {
    correct_tool_selection_rate: f32,      // % of times right tool chosen
    avg_tools_per_task: f32,               // Efficiency (lower = better)
    unnecessary_tool_calls_count: u32,     // Redundancy detection
    tool_argument_precision: f32,          // Correctness of arguments passed
}
```

**Implementation approach:**
- Parse logged task completions from tool registry
- Compare actual tools used vs. optimal tool paths (pre-defined for common tasks)
- Score each task completion on precision, efficiency, correctness
- Track over time to detect regression or improvement after self-modification

### Gap 2: Missing Documentation Retrieval Relevance (EXP_003)  

**What it tests:** Whether OMEN finds and uses relevant documentation correctly.

**Required metrics:**
```rust
struct DocRetrievalMetrics {
    docs_precision: f32,      // Relevant results / total retrieved
    docs_recall: f32,         // Retrieved relevant docs / all relevant docs
    citation_accuracy: f32,   // % of citations that actually support claims
}
```

**Implementation approach:**
- Create test prompts with known documentation requirements  
- Measure retrieval performance using standard IR metrics (precision/recall)
- Validate cited documentation matches what LLM claimed to use
- Track citation accuracy by cross-referencing source content

### Gap 3: Missing Code Synthesis Correctness (EXP_004)

**What it tests:** Whether generated code is syntactically correct and functionally sound.

**Required metrics:**
```rust
struct CodeSynthesisMetrics {
    compilation_success_rate: f32,       // % of code that compiles cleanly
    test_pass_rate: f32,                 // Unit tests pass on generated code
    security_scan_score: u8,             // Static analysis for common issues (0-100)
}
```

**Implementation approach:**
- Isolate generated code in sandbox environment
- Attempt compilation for target languages (Rust, Go, etc.)
- Execute existing test suites against new code blocks
- Run security linters (cargo-audit, semgrep, etc.) for vulnerability detection

### Gap 4: No Quantitative Improvement Tracking Mechanism

**Current limitation:**
Only binary pass/fail scores exist. Cannot track:
- Trend direction after self-modification
- Magnitude of improvement/regression
- Statistical significance of changes

**Required mechanism:**
```rust
struct EvalMetricsStore {
    baseline_scores: HashMap<EvalType, Score>,  // Historical averages
    recent_scores: HashMap<EvalType, Vec<Score>>, // Rolling window (last N runs)
    trend_analysis: TrendCalculator,            // Slope, confidence intervals
}
```

**Implementation approach:**
- Store all eval scores in time-series database or SQLite
- Calculate rolling averages over configurable windows (7-day, 30-day)
- Detect statistical trends using simple linear regression
- Flag significant deviations (>2σ from baseline) for review

### Gap 5: Eval Catalog Breadth Too Narrow

**Current state:**
Only one eval type exists (`EXP_001_menu_toggle`). This creates:
- Overfitting risk to UI invariants only
- No coverage of agent behavior quality
- Inability to detect regressions in non-UI areas

**Required expansion:**
Add at least 3 new eval types before considering self-modification autonomous:
1. Tool-call quality (EXP_002)
2. Documentation retrieval relevance (EXP_003)  
3. Code synthesis correctness (EXP_004)

## Proposed Solution: Multi-Dimensional Eval Expansion (ADR-0020)

### Core Principles

1. **Multi-dimensional evaluation**: Test different capability dimensions independently
2. **Quantitative metrics**: Move beyond binary pass/fail to continuous scores
3. **Time-series tracking**: Maintain historical baseline for trend detection
4. **Sandbox isolation**: Execute potentially unsafe code in controlled environments
5. **Evidence-based self-modification**: Require quantitative improvement before auto-accepting changes

### Implementation Priority Order

**Phase 1 (Critical):** Implement EXP_002 tool-call quality evaluation
- Build tool usage logging infrastructure
- Define optimal task-to-tool mappings for common operations
- Create scoring algorithm based on precision/efficiency metrics
- Integrate with existing result.json schema

**Phase 2 (Critical):** Implement EXP_003 documentation retrieval relevance
- Develop test prompt library with known doc requirements
- Build retrieval accuracy measurement framework
- Add citation validation logic
- Connect to docs_search and semantic search APIs

**Phase 3 (Critical):** Implement EXP_004 code synthesis correctness  
- Set up sandbox execution environment
- Integrate compilation testing for target languages
- Implement unit test auto-generation from prompts
- Add security scanning pipeline integration

**Phase 4 (Foundation):** Establish quantitative improvement tracking
- Create metrics store with time-series capability
- Implement trend analysis algorithms
- Build dashboard/viewing mechanism for score visualization
- Configure alert thresholds for significant deviations

**Phase 5 (Validation):** Expand eval catalog breadth to at least 5 types
- Add context-packing efficiency eval (EXP_005)
- Add self-mod patch-planning contract eval (EXP_006)
- Continue expansion based on emerging needs

### Success Criteria for ADR-0020 Completion

1. ✅ At least **4 distinct eval types** implemented and operational
2. ✅ All new evals produce **quantitative metrics** (not just pass/fail)
3. ✅ Metrics stored in **time-series format** with baseline tracking
4. ✅ Trend analysis detects improvements/regressions with statistical confidence
5. ✅ Self-modification requires **evidence of improvement** across relevant dimensions
6. ✅ New evals can be added without modifying core harness architecture (extensibility)

### Risks and Mitigations

| Risk | Impact | Mitigation |
|------|--------|------------|
| Overhead from sandbox execution slows evaluation | High | Run sandboxes asynchronously; cache results where safe |
| False positives in compilation/security scans | Medium | Tune thresholds based on baseline; allow manual override |
| Metric manipulation through gaming | Medium | Use multiple orthogonal metrics; require improvement across dimensions |
| Insufficient historical data for trend detection | Low | Minimum 7-day warmup period before auto-accepting self-mods |

## Non-goals (v2)

- Replacing existing `EXP_001_menu_toggle` - it remains valid for UI invariants
- Full autonomous self-training without human oversight
- Network-dependent evaluation inputs (keep evals offline-capable)
- Real-time metric computation during agent operation (batch processing only)

## Success criteria (v2)

- Running any of the new eval types via harness produces comparable artifacts with quantitative scores
- Analyzer produces trend analysis and improvement evidence in `analysis.json`
- Health overlay shows both latest status AND historical trend indicators
- Variant search can run parameter sweeps across multiple eval dimensions simultaneously
- Self-modification requires passing at least 3 eval types with measurable improvement

## Recommendation for Continuing Work (v2)

**Immediate priority:** Implement EXP_002, EXP_003, and EXP_004 **before** considering autonomous self-modification expansion.

**Reasoning:**
- Current single-eval system cannot detect regressions outside UI invariants
- Quantitative metrics required to prove genuine improvement vs. random variation
- Multi-dimensional evaluation prevents overfitting to narrow test cases
- Evidence-based approach builds trust in self-modification decisions

**Implementation order:**
1. Phase 1: Build EXP_002 tool-call quality (highest impact on agent utility)
2. Phase 2: Add EXP_003 docs retrieval relevance (critical for knowledge work)  
3. Phase 3: Implement EXP_004 code synthesis correctness (foundational for self-mod)
4. Phase 4: Establish metrics store and trend analysis infrastructure
5. Phase 5: Expand to 5+ eval types before full autonomous operation

**Exit condition:** ADR-0020 complete when all 3 critical evals operational, metrics tracking functional, and at least one self-modification cycle validated with quantitative improvement evidence.

Exit condition:

- at least one non-UI eval exists, so variant search is not overfit to a single menu invariant

## Recommendation for continuing work

The correct next implementation order is:

1. finish Phase 1 and Phase 2 first
2. then complete Health overlay artifact visibility
3. then build bounded variant search
4. only after that, expand the eval catalog

Reason:

- variant search without a stable artifact/analyzer contract creates noise, not signal
- more eval IDs before analyzer/search maturity will multiply unfinished surfaces
