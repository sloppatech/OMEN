## EvalTrend

**Syntax:**
```rs
pub struct EvalTrend {
    pub sample_count: usize,
    pub recent_window: usize,
    pub baseline_window: usize,
    pub recent_mean: f64,
    pub baseline_mean: f64,
    pub delta: f64,
    pub slope: f64,
    pub status: EvalTrendStatus,
}
```

**Description:**
Represents the statistical results of a trend analysis comparing recent data window metrics against a baseline period.

**Parameters:**
- `sample_count` — The total number of samples included in the evaluation.
- `recent_window` — The size of the most recent data window.
- `baseline_window` — The size of the historical baseline window used for comparison.
- `recent_mean` — The calculated arithmetic mean of the recent window.
- `baseline_mean` — The calculated arithmetic mean of the baseline window.
- `delta` — The difference between the recent mean and the baseline mean.
- `slope` — The calculated rate of change (gradient) over the evaluation period.
- `status` — The current `EvalTrendStatus` indicating the trend classification.

**Example:**
```rs
let trend = EvalTrend {
    sample_count: 100,
    recent_window: 10,
    baseline_window: 50,
    recent_mean: 12.5,
    baseline_mean: 10.0,
    delta: 2.5,
    slope: 0.05,
    status: EvalTrendStatus::Increasing,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EvalTrendStatus](EvalTrendStatus.md)
- [LatestEvalPointer](LatestEvalPointer.md)
- [EvalResult](EvalResult.md)
- [EvalAnalysis](EvalAnalysis.md)
- [EvalComputation](EvalComputation.md)
- [RunEvalOptions](RunEvalOptions.md)
- [RunSuiteOptions](RunSuiteOptions.md)
- [EvalSearchTrialSummary](EvalSearchTrialSummary.md)
<!-- OMEN:SEE_ALSO:END -->
