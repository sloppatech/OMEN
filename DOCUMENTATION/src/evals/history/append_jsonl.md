## append_jsonl

**Syntax:**
```rs
async fn append_jsonl(path: &Path, value: &impl Serialize) -> Result<()>
```

**Description:**
Appends a JSON-serialized object as a new line to the specified file, creating any missing parent directories in the process.

**Parameters:**
- `path` — The filesystem path where the JSONL entry should be written.
- `value` — The data structure to be serialized and appended to the file.

**Returns:**
An error if directory creation, file access, or serialization fails; otherwise, returns an empty Result.

**Example:**
```rs
let log_entry = serde_json::json!({ "event": "login", "id": 42 });
append_jsonl(Path::new("logs/history.jsonl"), &log_entry).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [append_history_point](append_history_point.md)
- [compute_trend_for_eval](compute_trend_for_eval.md)
- [load_history_points_for_eval](load_history_points_for_eval.md)
- [mean_score](mean_score.md)
- [slope_for_scores](slope_for_scores.md)
- [trend_reports_insufficient_history_below_window](trend_reports_insufficient_history_below_window.md)
<!-- OMEN:SEE_ALSO:END -->
