## EvalSuiteSummary

**Syntax:**
```rs
pub struct EvalSuiteSummary {
    pub version: String,
    pub suite_id: String,
    pub run_id: String,
    pub started_at_rfc3339: String,
    pub finished_at_rfc3339: String,
    pub passed: bool,
    pub score: f64,
    pub members: Vec<EvalSuiteMemberRunSummary>,
}
```

**Description:**
Represents the aggregated results and metadata for a specific evaluation suite execution.

**Parameters:**
- `version` — The version of the suite configuration used.
- `suite_id` — Unique identifier for the evaluation suite.
- `run_id` — Unique identifier for this specific execution instance.
- `started_at_rfc3339` — The start timestamp in RFC3339 format.
- `finished_at_rfc3339` — The completion timestamp in RFC3339 format.
- `passed` — Indicates whether the suite execution met the success criteria.
- `score` — The numerical performance metric achieved during the run.
- `members` — A collection of individual member run summaries included in the suite.

**Example:**
```rs
let summary = EvalSuiteSummary {
    version: "1.2.0".to_string(),
    suite_id: "llm-eval-01".to_string(),
    run_id: "run-abc-123".to_string(),
    started_at_rfc3339: "2023-10-27T10:00:00Z".to_string(),
    finished_at_rfc3339: "2023-10-27T10:05:00Z".to_string(),
    passed: true,
    score: 0.95,
    members: vec![],
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EvalSuiteMemberRunSummary](EvalSuiteMemberRunSummary.md)
- [LatestEvalPointer](LatestEvalPointer.md)
- [EvalResult](EvalResult.md)
- [EvalAnalysis](EvalAnalysis.md)
- [EvalComputation](EvalComputation.md)
- [RunEvalOptions](RunEvalOptions.md)
- [RunSuiteOptions](RunSuiteOptions.md)
- [EvalSearchTrialSummary](EvalSearchTrialSummary.md)
<!-- OMEN:SEE_ALSO:END -->
