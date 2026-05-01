## EvalSuiteSearchSummary

**Syntax:**
```rs
pub struct EvalSuiteSearchSummary {
    pub version: String,
    pub suite_id: String,
    pub run_id: String,
    pub started_at_rfc3339: String,
    pub finished_at_rfc3339: String,
    pub max_trials: usize,
    pub concurrency: usize,
    pub target_score: f64,
    pub trials: Vec<EvalSuiteSearchTrialSummary>,
    pub winner_run_id: Option<String>,
}
```

**Description:**
Represents a high-level summary of an evaluation suite search execution, containing metadata, timing information, and the results of individual trials.

**Parameters:**
- `version` — The schema version of the summary data.
- `suite_id` — Unique identifier for the evaluation suite.
- `run_id` — Unique identifier for the specific search run.
- `started_at_rfc3339` — The start timestamp in RFC3339 format.
- `finished_at_rfc3339` — The completion timestamp in RFC3339 format.
- `max_trials` — The maximum number of trials permitted during the search.
- `concurrency` — The number of parallel executions performed.
- `target_score` — The objective score threshold for the search.
- `trials` — A collection of individual trial summaries.
- `winner_run_id` — An optional identifier for the most successful run ID.

**Example:**
```rs
let summary = EvalSuiteSearchSummary {
    version: "1.0".to_string(),
    suite_id: "suite_abc".to_string(),
    run_id: "run_123".to_string(),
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
- [EvalSuiteSearchTrialSummary](EvalSuiteSearchTrialSummary.md)
- [LatestEvalPointer](LatestEvalPointer.md)
- [EvalResult](EvalResult.md)
- [EvalAnalysis](EvalAnalysis.md)
- [EvalComputation](EvalComputation.md)
- [RunEvalOptions](RunEvalOptions.md)
- [RunSuiteOptions](RunSuiteOptions.md)
- [EvalSearchTrialSummary](EvalSearchTrialSummary.md)
<!-- OMEN:SEE_ALSO:END -->
