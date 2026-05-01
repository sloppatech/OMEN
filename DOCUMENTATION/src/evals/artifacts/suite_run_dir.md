## suite_run_dir

**Syntax:**
```rs
pub fn suite_run_dir(suite_id: &str, run_id: &str) -> PathBuf
```

**Description:**
Constructs the filesystem path for a specific evaluation run directory by appending the suite and run identifiers to the base suite root directory.

**Parameters:**
- `suite_id` — A string slice representing the unique identifier of the suite.
- `run_id` — A string slice representing the unique identifier of the specific run.

**Returns:**
A `PathBuf` representing the absolute or relative path to the run's directory.

**Example:**
```rs
let run_path = suite_run_dir("llm-eval", "session-42");
// Resulting path: [suite_root]/llm-eval/session-42
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [suite_root_dir](suite_root_dir.md)
- [evals_root_dir](evals_root_dir.md)
- [run_dir](run_dir.md)
- [search_run_dir](search_run_dir.md)
- [suite_search_run_dir](suite_search_run_dir.md)
- [eval_index_path](eval_index_path.md)
- [cognition_lessons_path](cognition_lessons_path.md)
- [repo_root_dir](repo_root_dir.md)
<!-- OMEN:SEE_ALSO:END -->
