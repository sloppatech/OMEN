## unique_temp_dir

**Syntax:**
```rs
fn unique_temp_dir(name: &str) -> std::path::PathBuf
```

**Description:**
Creates a unique temporary directory path by combining the system's temp directory with a name and a nanosecond timestamp to ensure uniqueness. This function is used in tests to prevent naming collisions between concurrent test runs.

**Parameters:**
- `name` — A string slice used as a prefix for the generated directory name.

**Returns:**
A `PathBuf` representing the full path to the newly constructed unique temporary directory location (note: this does not create the actual directory on the filesystem).

**Example:**
```rs
// Generates a path like /tmp/omen-test-1678901234567890
let temp_path = unique_temp_dir("test");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [repo_map_loads_module_summary_index_from_documentation](repo_map_loads_module_summary_index_from_documentation.md)
- [repo_map_annotation_inserts_module_summary_once_per_directory](repo_map_annotation_inserts_module_summary_once_per_directory.md)
<!-- OMEN:SEE_ALSO:END -->
