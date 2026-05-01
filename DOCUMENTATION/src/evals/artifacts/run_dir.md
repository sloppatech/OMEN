## run_dir

**Syntax:**
```rs
pub fn run_dir(eval_id: &str, run_id: &str) -> PathBuf
```

**Description:**
Constructs a filesystem path pointing to a specific run directory within the evaluation root.

**Parameters:**
- `eval_id` — The identifier for the evaluation.
- `run_id` — The identifier for the specific execution run.

**Returns:**
A `PathBuf` representing the concatenated path of the evaluation root, evaluation ID, and run ID.

**Example:**
```rs
let path = run_dir("gpt4_eval", "run_001");
// Returns: [evals_root]/gpt4_eval/run_001
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [evals_root_dir](evals_root_dir.md)
- [search_run_dir](search_run_dir.md)
- [suite_root_dir](suite_root_dir.md)
- [suite_run_dir](suite_run_dir.md)
- [suite_search_run_dir](suite_search_run_dir.md)
- [eval_index_path](eval_index_path.md)
- [cognition_lessons_path](cognition_lessons_path.md)
- [repo_root_dir](repo_root_dir.md)
<!-- OMEN:SEE_ALSO:END -->
