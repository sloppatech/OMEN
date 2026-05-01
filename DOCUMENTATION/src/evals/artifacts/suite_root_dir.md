## suite_root_dir

**Syntax:**
```rs
pub fn suite_root_dir() -> PathBuf
```

**Description:**
Returns the file system path to the directory containing evaluation suites, located within the base evaluation root.

**Returns:**
A `PathBuf` representing the path to the "suites" subdirectory of the evaluation root directory.

**Example:**
```rs
let suites_path = suite_root_dir();
// Returns path/to/evals/root/suites
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [evals_root_dir](evals_root_dir.md)
- [run_dir](run_dir.md)
- [search_run_dir](search_run_dir.md)
- [suite_run_dir](suite_run_dir.md)
- [suite_search_run_dir](suite_search_run_dir.md)
- [eval_index_path](eval_index_path.md)
- [cognition_lessons_path](cognition_lessons_path.md)
- [repo_root_dir](repo_root_dir.md)
<!-- OMEN:SEE_ALSO:END -->
