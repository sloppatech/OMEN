## EvalHistoryPoint

**Syntax:**
```rs
pub struct EvalHistoryPoint {
    pub version: String,
    pub eval_id: String,
    pub run_id: String,
    pub scoring_version: String,
    pub finished_at_rfc3339: String,
    pub passed: bool,
    pub score: f64,
    pub execution_mode: EvalExecutionMode,
    pub capability: String,
    pub gating: bool,
    pub result_path: String,
}
```

**Description:**
Represents a single historical record of an evaluation execution, containing metadata, scoring results, and execution status.

**Parameters:**
- `version` — The schema version of the history point.
- `eval_id` — Unique identifier for the evaluation type.
- `run_id` — Unique identifier for the specific execution run.
- `scoring_version` — The version of the scoring logic applied.
- `finished_at_rfc3339` — Completion timestamp in RFC 3339 format.
- `passed` — Indicates whether the evaluation met the success criteria.
- `score` — The numerical value achieved during evaluation.
- `execution_mode` — The mode (e.g., online/offline) used for the execution.
- `capability` — The specific capability or feature being evaluated.
- `gating` — Indicates if this evaluation serves as a quality gate.
- `result_path` — Location of the detailed evaluation artifacts.

**Example:**
```rs
let history_entry = EvalHistoryPoint {
    version: "1.0".to_string(),
    eval_id: "llm-reasoning-test".to_string(),
    run_id: "run-abc-123".to_string(),
    scoring_version: "v2".to_string(),
    finished_at_rfc3339: "2023-10-27T10:00:00Z".to_string(),
    passed: true,
    score: 0.95,
    execution_mode: EvalExecutionMode::Batch,
    capability: "logic".to_string(),
    gating: true,
    result_path: "/outputs/results.json".to_string(),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LatestEvalPointer](LatestEvalPointer.md)
- [EvalResult](EvalResult.md)
- [EvalAnalysis](EvalAnalysis.md)
- [EvalComputation](EvalComputation.md)
- [RunEvalOptions](RunEvalOptions.md)
- [RunSuiteOptions](RunSuiteOptions.md)
- [EvalSearchTrialSummary](EvalSearchTrialSummary.md)
- [EvalSearchSummary](EvalSearchSummary.md)
<!-- OMEN:SEE_ALSO:END -->
