## load_history_points_for_eval

**Syntax:**
```rs
async fn load_history_points_for_eval(eval_id: &str) -> Vec<EvalHistoryPoint>
```

**Description:**
Asynchronously reads the evaluation index file and retrieves all history points associated with a specific evaluation ID.

**Parameters:**
- `eval_id` — A string slice representing the unique identifier used to filter the history points.

**Returns:**
A vector of `EvalHistoryPoint` objects that match the provided `eval_id`. Returns an empty vector if the index file cannot be read or no matches are found.

**Example:**
```rs
let history = load_history_points_for_eval("exp-001").await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [append_history_point](append_history_point.md)
- [append_jsonl](append_jsonl.md)
- [compute_trend_for_eval](compute_trend_for_eval.md)
- [mean_score](mean_score.md)
- [slope_for_scores](slope_for_scores.md)
- [trend_reports_insufficient_history_below_window](trend_reports_insufficient_history_below_window.md)
<!-- OMEN:SEE_ALSO:END -->
