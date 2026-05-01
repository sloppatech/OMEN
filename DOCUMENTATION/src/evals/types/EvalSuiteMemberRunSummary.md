## EvalSuiteMemberRunSummary

**Syntax:**
```rs
pub struct EvalSuiteMemberRunSummary {
    pub eval_id: String,
    pub run_id: String,
    pub passed: bool,
    pub score: f64,
    pub weight: f64,
    pub required: bool,
    pub contribute_to_score: bool,
    pub result_path: String,
}
```

**Description:**
Represents the execution results and metadata for an individual member within an evaluation suite run.

**Parameters:**
- `eval_id` — The unique identifier of the evaluation.
- `run_id` — The unique identifier for the specific execution run.
- `passed` — Indicates whether the member passed its evaluation criteria.
- `score` — The numerical score achieved by this member.
- `weight` — The relative importance or weight of this member within the suite.
- `required` — Whether this member is mandatory for the overall suite to be considered successful.
- `contribute_to_score` — Indicates if this member's score affects the aggregate suite score.
- `result_path` — The file system path to the detailed results or artifacts for this member.

**Example:**
```rs
let summary = EvalSuiteMemberRunSummary {
    eval_id: "eval_001".to_string(),
    run_id: "run_abc".to_string(),
    passed: true,
    score: 1.0,
    weight: 0.5,
    required: true,
    contribute_to_score: true,
    result_path: "/logs/results.json".to_string(),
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
