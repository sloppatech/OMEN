## evals_root_dir

**Syntax:**
```rs
pub fn evals_root_dir() -> PathBuf
```

**Description:**
Returns the filesystem path to the evaluations directory, located within the `.omen/evals` subdirectory of the repository root.

**Returns:**
A `PathBuf` representing the absolute path to the evaluations directory.

**Example:**
```rs
let eval_path = evals_root_dir();
println!("Eval directory: {:?}", eval_path);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [repo_root_dir](repo_root_dir.md)
- [run_dir](run_dir.md)
- [search_run_dir](search_run_dir.md)
- [suite_root_dir](suite_root_dir.md)
- [suite_run_dir](suite_run_dir.md)
- [suite_search_run_dir](suite_search_run_dir.md)
- [eval_index_path](eval_index_path.md)
- [cognition_lessons_path](cognition_lessons_path.md)
<!-- OMEN:SEE_ALSO:END -->
