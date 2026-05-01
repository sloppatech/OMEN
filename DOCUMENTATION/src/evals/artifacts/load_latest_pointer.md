## load_latest_pointer

**Syntax:**
```rs
pub async fn load_latest_pointer() -> Option<LatestEvalPointer>
```

**Description:**
Attempts to read and deserialize the `latest.json` file from the evaluation root directory into a pointer object.

**Returns:**
An `Option<LatestEvalPointer>` containing the deserialized data if the file exists and is valid JSON, otherwise `None`.

**Example:**
```rs
if let Some(pointer) = load_latest_pointer().await {
    println!("Loaded pointer: {:?}", pointer);
}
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
