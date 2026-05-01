## mean_score

**Syntax:**
```rs
fn mean_score<I>(scores: I) -> f64
where
    I: Iterator<Item = f64>,
```

**Description:**
Calculates the arithmetic mean of a series of floating-point numbers provided by an iterator.

**Parameters:**
- `scores` — An iterator yielding `f64` values.

**Returns:**
The calculated average as an `f64`, or `0.0` if the input iterator is empty.

**Example:**
```rs
let values = vec![1.0, 2.0, 3.0, 4.0];
let avg = mean_score(values.into_iter()); // Returns 2.5
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [append_history_point](append_history_point.md)
- [append_jsonl](append_jsonl.md)
- [compute_trend_for_eval](compute_trend_for_eval.md)
- [load_history_points_for_eval](load_history_points_for_eval.md)
- [slope_for_scores](slope_for_scores.md)
- [trend_reports_insufficient_history_below_window](trend_reports_insufficient_history_below_window.md)
<!-- OMEN:SEE_ALSO:END -->
