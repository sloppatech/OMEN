## append_history_point

**Syntax:**
```rs
pub(super) async fn append_history_point(result: &EvalResult, result_path: &Path) -> Result<()>
```

**Description:**
Appends a new evaluation record to the historical JSONL index. It transforms an `EvalResult` into a standardized `EvalHistoryPoint` and persists it to the global evaluation index.

**Parameters:**
- `result` — The evaluation result containing metadata such as IDs, scores, and timestamps.
- `result_path` — The filesystem path to the specific evaluation output.

**Returns:**
A `Result` indicating whether the append operation was successful.

**Example:**
```rs
append_history_point(&eval_result, &Path::new("outputs/eval_01.json")).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [append_jsonl](append_jsonl.md)
- [compute_trend_for_eval](compute_trend_for_eval.md)
- [load_history_points_for_eval](load_history_points_for_eval.md)
- [mean_score](mean_score.md)
- [slope_for_scores](slope_for_scores.md)
- [trend_reports_insufficient_history_below_window](trend_reports_insufficient_history_below_window.md)
<!-- OMEN:SEE_ALSO:END -->
