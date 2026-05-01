## test_file_path

**Syntax:**
```rs
test_file_path(name: &str) -> std::path::PathBuf
```

**Description:**
Creates a standardized directory structure within `target/read_file_tests` and returns a unique path pointing to the specified file name within that test location. This ensures consistent setup for testing file operations.

**Parameters:**
- `name` — The desired filename or relative subpath to be included in the test directory.

**Returns:**
A `std::path::PathBuf` representing the full, absolute path where the test artifact should reside.

**Example:**
```rs
let file_path = test_file_path("test_data/input.txt");
// The resulting file_path will point to target/read_file_tests/test_data/input.txt
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [read_file_delta_reports_changes_since_last_seen_version](read_file_delta_reports_changes_since_last_seen_version.md)
- [read_file_delta_reports_unchanged_when_basis_matches_current_content](read_file_delta_reports_unchanged_when_basis_matches_current_content.md)
- [read_file_delta_falls_back_to_raw_when_no_basis_in_safe_mode](read_file_delta_falls_back_to_raw_when_no_basis_in_safe_mode.md)
- [read_file_hybrid_includes_map_and_exact_snippets](read_file_hybrid_includes_map_and_exact_snippets.md)
<!-- OMEN:SEE_ALSO:END -->
