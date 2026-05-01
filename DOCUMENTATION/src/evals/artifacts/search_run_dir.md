## search_run_dir

**Syntax:**
```rs
pub fn search_run_dir(search_run_id: &str) -> PathBuf
```

**Description:**
Constructs the file system path to a specific search run directory located within the evaluation root's search subdirectory.

**Parameters:**
- `search_run_id` — A string slice representing the unique identifier for the search run.

**Returns:**
A `PathBuf` containing the full path to the specified search run directory.

**Example:**
```rs
let run_path = search_run_dir("experiment_01");
// Result: [evals_root]/search/experiment_01
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [evals_root_dir](evals_root_dir.md)
- [run_dir](run_dir.md)
- [suite_root_dir](suite_root_dir.md)
- [suite_run_dir](suite_run_dir.md)
- [suite_search_run_dir](suite_search_run_dir.md)
- [eval_index_path](eval_index_path.md)
- [cognition_lessons_path](cognition_lessons_path.md)
- [repo_root_dir](repo_root_dir.md)
<!-- OMEN:SEE_ALSO:END -->
