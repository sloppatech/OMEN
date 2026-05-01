## write_json

**Syntax:**
```rs
pub async fn write_json(path: &Path, v: &impl Serialize) -> Result<()>
```

**Description:**
Asynchronously writes a serializable value to a file in pretty-printed JSON format, automatically creating any missing parent directories.

**Parameters:**
- `path` — The filesystem path where the JSON file will be created.
- `v` — The data object to be serialized.

**Returns:**
A `Result<()>` indicating success or an error if directory creation or file writing fails.

**Example:**
```rs
let data = serde_json::json!({ "status": "success", "id": 123 });
write_json(Path::new("artifacts/result.json"), &data).await?;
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
