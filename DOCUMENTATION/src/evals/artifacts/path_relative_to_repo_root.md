## path_relative_to_repo_root

**Syntax:**
```rs
pub(crate) fn path_relative_to_repo_root(path: &Path) -> String
```

**Description:**
Converts an absolute filesystem path into a path relative to the repository root. If the provided path does not reside within the repository root, the full path is returned as a string.

**Parameters:**
- `path` — The `&Path` to be converted.

**Returns:**
A `String` representing the path stripped of its repository root prefix, or the original path if no prefix match is found.

**Example:**
```rs
// If repo_root is "/project" and path is "/project/src/main.rs"
let relative = path_relative_to_repo_root(Path::new("/project/src/main.rs"));
assert_eq!(relative, "src/main.rs");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [repo_root_dir](repo_root_dir.md)
- [evals_root_dir](evals_root_dir.md)
- [run_dir](run_dir.md)
- [search_run_dir](search_run_dir.md)
- [suite_root_dir](suite_root_dir.md)
- [suite_run_dir](suite_run_dir.md)
- [suite_search_run_dir](suite_search_run_dir.md)
- [eval_index_path](eval_index_path.md)
<!-- OMEN:SEE_ALSO:END -->
