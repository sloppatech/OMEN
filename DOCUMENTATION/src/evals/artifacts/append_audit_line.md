## append_audit_line

**Syntax:**
```rs
pub async fn append_audit_line(category: &str, entry: &str)
```

**Description:**
Appends a timestamped JSON record to the system's audit log file (`audit.jsonl`). The function fails silently if the log directory is unreachable or the file cannot be opened for writing.

**Parameters:**
- `category` — A string slice representing the classification of the audit event.
- `entry` — A string slice containing the specific details of the log entry.

**Example:**
```rs
append_audit_line("system_event", "Service started successfully").await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [evals_root_dir](evals_root_dir.md)
- [run_dir](run_dir.md)
- [search_run_dir](search_run_dir.md)
- [suite_root_dir](suite_root_dir.md)
- [suite_run_dir](suite_run_dir.md)
- [suite_search_run_dir](suite_search_run_dir.md)
- [eval_index_path](eval_index_path.md)
- [cognition_lessons_path](cognition_lessons_path.md)
<!-- OMEN:SEE_ALSO:END -->
