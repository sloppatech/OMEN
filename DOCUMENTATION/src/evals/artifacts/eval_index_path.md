## eval_index_path

**Syntax:**
```rs
pub fn eval_index_path() -> PathBuf
```

**Description:**
Returns the file system path to the `index.jsonl` file located within the evaluation root directory.

**Returns:**
A `PathBuf` pointing to the index JSONL file.

**Example:**
```rs
let path = eval_index_path();
// Returns path/to/evals_root/index.jsonl
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [evals_root_dir](evals_root_dir.md)
- [run_dir](run_dir.md)
- [search_run_dir](search_run_dir.md)
- [suite_root_dir](suite_root_dir.md)
- [suite_run_dir](suite_run_dir.md)
- [suite_search_run_dir](suite_search_run_dir.md)
- [cognition_lessons_path](cognition_lessons_path.md)
- [repo_root_dir](repo_root_dir.md)
<!-- OMEN:SEE_ALSO:END -->
