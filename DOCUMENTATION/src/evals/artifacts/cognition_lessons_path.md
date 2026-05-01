## cognition_lessons_path

**Syntax:**
```rs
pub fn cognition_lessons_path() -> PathBuf
```

**Description:**
Returns the filesystem path to the cognition lessons JSON file located within the `.omen/cognition` directory of the repository root.

**Returns:**
A `PathBuf` pointing to the `lessons.json` artifact.

**Example:**
```rs
let path = cognition_lessons_path();
// Returns: .../.omen/cognition/lessons.json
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
