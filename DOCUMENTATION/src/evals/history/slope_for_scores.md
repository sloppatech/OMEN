## slope_for_scores

**Syntax:**
```rs
fn slope_for_scores<I>(scores: I) -> f64
where
    I: Iterator<Item = f64>
```

**Description:**
Calculates the linear rate of change between the first and last elements in a sequence of scores.

**Parameters:**
- `scores` — An iterator yielding `f64` values representing the score history.

**Returns:**
The calculated slope as an `f64`. Returns `0.0` if the input contains one or fewer elements.

**Example:**
```rs
let scores = vec![10.0, 20.0, 30.0];
let trend = slope_for_scores(scores.into_iter());
// trend is 10.0
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [append_history_point](append_history_point.md)
- [append_jsonl](append_jsonl.md)
- [compute_trend_for_eval](compute_trend_for_eval.md)
- [load_history_points_for_eval](load_history_points_for_eval.md)
- [mean_score](mean_score.md)
- [trend_reports_insufficient_history_below_window](trend_reports_insufficient_history_below_window.md)
<!-- OMEN:SEE_ALSO:END -->
