## make_run_id

**Syntax:**
```rs
pub fn make_run_id() -> String
```

**Description:**
Generates a unique identifier for a run using a UTC timestamp, the current process ID, and a random 8-character suffix.

**Returns:**
A formatted `String` containing the timestamp, PID, and UUID fragment.

**Example:**
```rs
let run_id = make_run_id();
// Example output: "20231027_143005_pid1234_a1b2c3d4"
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
