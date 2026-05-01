## compute_trend_for_eval

**Syntax:**
```rs
pub(super) async fn compute_trend_for_eval(eval_id: &str) -> Option<EvalTrend>
```

**Description:**
Calculates the performance trend for a specific evaluation by comparing scores within a recent window against a historical baseline window.

**Parameters:**
- `eval_id` — A string slice representing the unique identifier of the evaluation to analyze.

**Returns:**
An `Option<EvalTrend>` containing statistical metrics (means, delta, slope) and the calculated trend status, or `None` if the computation fails.

**Example:**
```rs
let trend = compute_trend_for_eval("model-performance-test").await;

if let Some(t) = trend {
    println!("Trend Status: {:?}", t.status);
    println!("Score Delta: {:.4}", t.delta);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [load_history_points_for_eval](load_history_points_for_eval.md)
- [mean_score](mean_score.md)
- [slope_for_scores](slope_for_scores.md)
- [append_history_point](append_history_point.md)
- [append_jsonl](append_jsonl.md)
- [trend_reports_insufficient_history_below_window](trend_reports_insufficient_history_below_window.md)
<!-- OMEN:SEE_ALSO:END -->
