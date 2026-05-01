## suite_search_run_dir

**Syntax:**
```rs
pub fn suite_search_run_dir(suite_id: &str, run_id: &str) -> PathBuf
```

**Description:**
Constructs the filesystem path to a specific search run directory within an evaluation suite.

**Parameters:**
- `suite_id` — The unique identifier for the evaluation suite.
- `run_id` — The unique identifier for the specific search run.

**Returns:**
A `PathBuf` representing the path to the search directory for the specified run.

**Example:**
```rs
let path = suite_search_run_dir("my_suite", "run_001");
// Resulting path: [suite_root]/my_suite/search/run_001
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [suite_root_dir](suite_root_dir.md)
- [evals_root_dir](evals_root_dir.md)
- [run_dir](run_dir.md)
- [search_run_dir](search_run_dir.md)
- [suite_run_dir](suite_run_dir.md)
- [eval_index_path](eval_index_path.md)
- [cognition_lessons_path](cognition_lessons_path.md)
- [repo_root_dir](repo_root_dir.md)
<!-- OMEN:SEE_ALSO:END -->
