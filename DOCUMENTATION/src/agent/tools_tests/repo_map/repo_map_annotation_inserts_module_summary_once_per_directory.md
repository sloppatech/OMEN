## repo_map_annotation_inserts_module_summary_once_per_directory

**Syntax:**
```rs
fn repo_map_annotation_inserts_module_summary_once_per_directory()
```

**Description:**
Validates that module summaries are correctly inserted into repository map text exactly once per directory based on the provided mapping. It ensures no duplicates occur for a given directory path and all expected entries are present.

**Example:**
```rs
// Test setup verifying annotation logic
let root = std::path::Path::new("/repo");
let summaries = std::collections::BTreeMap::from([
    ("src/app_core".to_string(), "Sovereign runtime state..."),
    ("src/agent".to_string(), "Agent-facing tool orchestration..."),
]);
// Execution and assertions on the annotated output string
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [unique_temp_dir](unique_temp_dir.md)
- [repo_map_loads_module_summary_index_from_documentation](repo_map_loads_module_summary_index_from_documentation.md)
<!-- OMEN:SEE_ALSO:END -->
