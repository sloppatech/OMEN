## EvalAnalysis

**Syntax:**
```rs
pub struct EvalAnalysis {
    pub version: String,
    pub eval_id: String,
    pub run_id: String,
    pub summary: String,
    pub root_causes: Vec<String>,
    pub next_steps: Vec<String>,
    pub remember: Vec<String>,
    #[serde(default)]
    pub trend: Option<EvalTrend>,
}
```

**Description:**
A structure containing the detailed results of an evaluation run, including identification metadata, a summary of findings, and lists for root causes, next steps, and key takeaways.

**Example:**
```rs
let analysis = EvalAnalysis {
    version: "1.0".to_string(),
    eval_id: "eval-001".to_string(),
    run_id: "run-abc-123".to_string(),
    summary: "Performance degradation detected.".to_string(),
    root_causes: vec!["High CPU usage in worker node".to_string()],
    next_steps: vec!["Scale cluster size".to_string()],
    remember: vec!["Monitor memory leaks".to_string()],
    trend: None,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EvalTrend](EvalTrend.md)
- [LatestEvalPointer](LatestEvalPointer.md)
- [EvalResult](EvalResult.md)
- [EvalComputation](EvalComputation.md)
- [RunEvalOptions](RunEvalOptions.md)
- [RunSuiteOptions](RunSuiteOptions.md)
- [EvalSearchTrialSummary](EvalSearchTrialSummary.md)
- [EvalSearchSummary](EvalSearchSummary.md)
<!-- OMEN:SEE_ALSO:END -->
