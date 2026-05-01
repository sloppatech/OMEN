## EvalTrendStatus

**Syntax:**
```rs
pub enum EvalTrendStatus {
    Improving,
    Flat,
    Regressing,
    InsufficientHistory,
}
```

**Description:**
Represents the directional trend of an evaluation metric over time, indicating whether performance is improving, stable, declining, or lacks enough data for analysis.

**Example:**
```rs
let status = EvalTrendStatus::Improving;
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
