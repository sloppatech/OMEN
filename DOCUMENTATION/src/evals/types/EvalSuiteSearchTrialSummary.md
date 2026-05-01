## EvalSuiteSearchTrialSummary

**Syntax:**
```rs
pub struct EvalSuiteSearchTrialSummary {
    pub suite_run_id: String,
    pub passed: bool,
    pub score: f64,
    pub suite_path: String,
}
```

**Description:**
Represents a summary of the results from an individual search trial within an evaluation suite.

**Parameters:**
- `suite_run_id` — The unique identifier for the specific execution run.
- `passed` — Indicates whether the trial met the success criteria.
- `score` — The numerical performance metric achieved during the trial.
- `suite_path` — The file system path or resource locator for the evaluation suite.

**Example:**
```rs
let summary = EvalSuiteSearchTrialSummary {
    suite_run_id: "run_001".to_string(),
    passed: true,
    score: 0.85,
    suite_path: "src/evals/test_suite.yaml".to_string(),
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
