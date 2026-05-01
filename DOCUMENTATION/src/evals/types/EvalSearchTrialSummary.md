## EvalSearchTrialSummary

**Syntax:**
```rs
pub struct EvalSearchTrialSummary {
    pub run_id: String,
    pub passed: bool,
    pub score: f64,
    pub result_path: String,
}
```

**Description:**
Represents a summary of an individual evaluation search trial, containing the outcome status and associated metrics.

**Fields:**
- `run_id` — The unique identifier for the execution run.
- `passed` — Indicates whether the trial met the required success criteria.
- `score` — The numerical performance metric achieved during the trial.
- `result_path` — The file system path to the detailed trial results.

**Example:**
```rs
let summary = EvalSearchTrialSummary {
    run_id: String::from("trial-001"),
    passed: true,
    score: 0.95,
    result_path: String::from("/logs/results.json"),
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
- [EvalSearchSummary](EvalSearchSummary.md)
- [EvalSuiteMemberRunSummary](EvalSuiteMemberRunSummary.md)
<!-- OMEN:SEE_ALSO:END -->
