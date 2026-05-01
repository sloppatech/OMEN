## EvalSearchSummary

**Syntax:**
```rs
pub struct EvalSearchSummary {
    pub version: String,
    pub eval_id: String,
    pub run_id: String,
    pub started_at_rfc3339: String,
    pub finished_at_rfc3339: String,
    pub max_trials: usize,
    pub concurrency: usize,
    pub target_score: f6    6,
    pub trials: Vec<EvalSearchTrialSummary>,
    pub winner_run_id: Option<String>,
}
```

**Description:**
Provides a high-level summary of an evaluation search process, containing metadata, execution constraints, and results.

**Parameters:**
- `version` — The schema version of the evaluation.
- `eval_id` — Unique identifier for the evaluation task.
- `run_id` — Unique identifier for this specific execution run.
- `started_at_rfc3339` — The start timestamp formatted as an RFC3339 string.
- `finished_at_rfc3339` — The completion timestamp formatted as an RFC3339 string.
- `max_trials` — The maximum number of allowed trials in the search.
- `concurrency` — The number of parallel trials permitted during execution.
- `target_score` — The performance threshold required to satisfy the evaluation.
- `trials` — A collection of detailed summaries for each individual trial performed.
- `winner_run_id` — An optional identifier for the run that achieved the best result.

**Example:**
```rs
let summary = EvalSearchSummary {
    version: "1.0".to_string(),
    eval_id: "eval-abc".to_string(),
    run_id: "run-123".to_string(),
    started_at_rfc3339: "2023-10-01T10:00:00Z".to_string(),
    finished_at_rfc3339: "2023-10-01T10:05:00Z".to_string(),
    max_trials: 10,
    concurrency: 2,
    target_score: 0.95,
    trials: vec![],
    winner_run_id: None,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EvalSearchTrialSummary](EvalSearchTrialSummary.md)
- [LatestEvalPointer](LatestEvalPointer.md)
- [EvalResult](EvalResult.md)
- [EvalAnalysis](EvalAnalysis.md)
- [EvalComputation](EvalComputation.md)
- [RunEvalOptions](RunEvalOptions.md)
- [RunSuiteOptions](RunSuiteOptions.md)
- [EvalSuiteMemberRunSummary](EvalSuiteMemberRunSummary.md)
<!-- OMEN:SEE_ALSO:END -->
