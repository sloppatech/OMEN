## repo_root_dir

**Syntax:**
```rs
pub fn repo_root_dir() -> PathBuf
```

**Description:**
Returns the absolute path to the root of the Git repository by executing `git rev-parse --show-toplevel`. If the current directory is not within a Git repository, it falls back to returning the canonicalized current working directory.

**Returns:**
A `PathBuf` representing the canonicalized repository root or the current working directory.

**Example:**
```rs
let root = repo_root_dir();
println!("Project root: {:?}", root);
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
