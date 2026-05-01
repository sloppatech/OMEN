## load_cognition_lessons_sync

**Syntax:**
```rs
pub fn load_cognition_lessons_sync(limit: usize) -> Vec<CognitionLesson>
```

**Description:**
Synchronously loads and parses cognition lessons from the local filesystem, returning a list sorted by most recent update time.

**Parameters:**
- `limit` — The maximum number of lessons to retrieve, subject to the global maximum capacity limit.

**Returns:**
A vector of `CognitionLesson` objects sorted descending by timestamp; returns an empty vector if the file cannot be read or parsed.

**Example:**
```rs
let recent_lessons = load_cognition_lessons_sync(5);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [cognition_lessons_path](cognition_lessons_path.md)
- [evals_root_dir](evals_root_dir.md)
- [run_dir](run_dir.md)
- [search_run_dir](search_run_dir.md)
- [suite_root_dir](suite_root_dir.md)
- [suite_run_dir](suite_run_dir.md)
- [suite_search_run_dir](suite_search_run_dir.md)
- [eval_index_path](eval_index_path.md)
<!-- OMEN:SEE_ALSO:END -->
