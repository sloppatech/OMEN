## repo_map_loads_module_summary_index_from_documentation

**Syntax:**
```rs
fn repo_map_loads_module_summary_index_from_documentation()
```

**Description:**
Verifies that `load_module_summary_index` correctly reads and parses module summary indices from `_module_summary.md` documentation files within the project directory structure.

**Parameters:**
None (unit test function)

**Returns:**
N/A (test assertion-based verification)

**Example:**
```rs
// The test creates a mock directory structure:
// DOCUMENTATION/src/app_core/_module_summary.md
// containing module metadata, then verifies the index loads correctly.

let root = unique_temp_dir("repo-map-summary-index");
let doc_dir = root.join("DOCUMENTATION").join("src").join("app_core");
std::fs::create_dir_all(&doc_dir).unwrap();

std::fs::write(
    doc_dir.join("_module_summary.md"),
    "# Module: `src/app_core`\n\n## Purpose\nSovereign runtime state and command orchestration.\n",
).unwrap();

let summaries = super::super::load_module_summary_index(&root);
assert_eq!(
    summaries.get("src/app_core"),
    Some(&"Sovereign runtime state and command orchestration.".to_string())
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [unique_temp_dir](unique_temp_dir.md)
- [repo_map_annotation_inserts_module_summary_once_per_directory](repo_map_annotation_inserts_module_summary_once_per_directory.md)
<!-- OMEN:SEE_ALSO:END -->
