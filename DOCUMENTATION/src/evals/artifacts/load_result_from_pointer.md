## load_result_from_pointer

**Syntax:**
```rs
pub async fn load_result_from_pointer(ptr: &LatestEvalPointer) -> Option<EvalResult>
```

**Description:**
Asynchronously reads and deserializes an evaluation result from the file path resolved by the provided pointer.

**Parameters:**
- `ptr` — A reference to a `LatestEvalPointer` containing the path to the target result file.

**Returns:**
An `Option<EvalResult>` containing the parsed data, or `None` if the file cannot be read or deserialization fails.

**Example:**
```rs
let result = load_result_from_pointer(&ptr).await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [resolve_pointer_path](resolve_pointer_path.md)
- [evals_root_dir](evals_root_dir.md)
- [run_dir](run_dir.md)
- [search_run_dir](search_run_dir.md)
- [suite_root_dir](suite_root_dir.md)
- [suite_run_dir](suite_run_dir.md)
- [suite_search_run_dir](suite_search_run_dir.md)
- [eval_index_path](eval_index_path.md)
<!-- OMEN:SEE_ALSO:END -->
