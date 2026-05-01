## EvalComputation

**Syntax:**
```rs
pub struct EvalComputation {
    pub passed: bool,
    pub score: f64,
    pub metrics: serde_json::Value,
    pub failures: Vec<String>,
}
```

**Description:**
Represents the outcome of an evaluation process, containing success status, numerical performance, and associated metadata.

**Parameters:**
- `passed` — Indicates whether the computation met the predefined success criteria.
- `score` — The numerical value representing the evaluation result.
- `metrics` — A JSON object containing additional arbitrary evaluation metrics.
- `failures` — A list of strings describing specific errors or failed checks encountered.

**Example:**
```rs
let result = EvalComputation {
    passed: false,
    score: 0.42,
    metrics: serde_json::json!({ "accuracy": 0.42 }),
    failures: vec!["Threshold not met".to_string()],
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LatestEvalPointer](LatestEvalPointer.md)
- [EvalResult](EvalResult.md)
- [EvalAnalysis](EvalAnalysis.md)
- [RunEvalOptions](RunEvalOptions.md)
- [RunSuiteOptions](RunSuiteOptions.md)
- [EvalSearchTrialSummary](EvalSearchTrialSummary.md)
- [EvalSearchSummary](EvalSearchSummary.md)
- [EvalSuiteMemberRunSummary](EvalSuiteMemberRunSummary.md)
<!-- OMEN:SEE_ALSO:END -->
