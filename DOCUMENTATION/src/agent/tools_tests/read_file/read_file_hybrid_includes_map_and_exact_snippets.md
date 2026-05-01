## read_file_hybrid_includes_map_and_exact_snippets

**Syntax:**
```rs
async fn read_file_hybrid_includes_map_and_exact_snippets()
```

**Description:**
This test function validates the functionality of `FileReadTool` by creating a temporary source file and executing the tool. It asserts that the resulting output contains comprehensive mappings for defined symbols, alongside extracted exact code snippets.

**Parameters:**
None

**Returns:**
Unit (It executes internal assertions rather than returning a value).

**Example:**
```rs
// The function internally performs setup by:
// 1. Creating a temporary file containing sample functions.
// 2. Initializing the FileReadTool with tracking mechanisms.
// 3. Calling tool.execute() with parameters specifying the path, session ID, and 'hybrid' view type.
// 4. Asserting that the output contains "File map:", "Symbols:", and "--- exact snippets ---", confirming successful comprehensive extraction.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [test_file_path](test_file_path.md)
- [read_file_delta_reports_changes_since_last_seen_version](read_file_delta_reports_changes_since_last_seen_version.md)
- [read_file_delta_reports_unchanged_when_basis_matches_current_content](read_file_delta_reports_unchanged_when_basis_matches_current_content.md)
- [read_file_delta_falls_back_to_raw_when_no_basis_in_safe_mode](read_file_delta_falls_back_to_raw_when_no_basis_in_safe_mode.md)
<!-- OMEN:SEE_ALSO:END -->
