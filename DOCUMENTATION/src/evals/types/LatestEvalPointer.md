## LatestEvalPointer

**Syntax:**
```rs
pub struct LatestEvalPointer {
    pub eval_id: String,
    pub run_id: String,
    pub result_path: String,
    pub analysis_path: Option<String>,
    pub updated_at_rfc3339: String,
}
```

**Description:**
Contains metadata and file system references for the most recent evaluation execution.

**Parameters:**
- `eval_id` — The unique identifier of the evaluation.
- `run_id` — The unique identifier of the specific run.
- `result_path` — The file path to the raw evaluation results.
- `analysis_path` — An optional file path to the generated analysis report.
- `updated_at_rfc3339` — The timestamp of the last update, formatted according to RFC3339.

**Example:**
```rs
let pointer = LatestEvalPointer {
    eval_id: "eval-001".to_string(),
    run_id: "run-99".to_string(),
    result_path: "/exports/results.json".to_string(),
    analysis_path: Some("/exports/analysis.json".to_string()),
    updated_at_rfc3339: "2023-10-27T10:00:00Z".to_string(),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EvalResult](EvalResult.md)
- [EvalAnalysis](EvalAnalysis.md)
- [EvalComputation](EvalComputation.md)
- [RunEvalOptions](RunEvalOptions.md)
- [RunSuiteOptions](RunSuiteOptions.md)
- [EvalSearchTrialSummary](EvalSearchTrialSummary.md)
- [EvalSearchSummary](EvalSearchSummary.md)
- [EvalSuiteMemberRunSummary](EvalSuiteMemberRunSummary.md)
<!-- OMEN:SEE_ALSO:END -->
