## resolve_pointer_path

**Syntax:**
```rs
pub(crate) fn resolve_pointer_path(p: &str) -> PathBuf
```

**Description:**
Converts a string slice into a `PathBuf` by resolving relative paths against the repository root directory.

**Parameters:**
- `p` — The input path string to be resolved.

**Returns:**
A `PathBuf` containing the absolute path if the input was absolute, otherwise the path joined with the repository root.

**Example:**
```rs
// If repo_root_dir() returns "/home/user/repo"
let path = resolve_pointer_path("data/config.json");
// Returns: "/home/user/repo/data/config.json"

let absolute = resolve_pointer_path("/etc/systemd/unit");
// Returns: "/etc/systemd/unit"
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
