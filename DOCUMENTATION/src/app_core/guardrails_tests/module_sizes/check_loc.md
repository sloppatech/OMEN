## check_loc

**Syntax:**
```rs
fn check_loc(root: &str, max_lines: usize, exclude_prefix: Option<&str>) -> Vec<String>
```

**Description:**
Recursively scans a directory or single file for Rust source code files exceeding a specified line limit. It returns a vector of formatted strings identifying "offenders" that violate the constraint.

**Parameters:**
- `root` — The path to a file or directory root to scan.
- `max_lines` — The maximum allowed number of lines; files exceeding this are flagged.
- `exclude_prefix` — An optional string prefix; any file path containing this prefix is skipped during the scan.

**Returns:**
A vector of strings, each formatted as `"path: N lines (max M)"`, representing files that exceed the line limit. The list is empty if no violations are found or if the root path does not exist.

**Example:**
```rs
// Check all .rs files in 'src' allowing up to 100 lines, excluding paths with "test"
let violations = check_loc("src", 100, Some("test"));
for msg in violations {
    println!("Offender: {}", msg);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [phase5_designated_modules_stay_small](phase5_designated_modules_stay_small.md)
- [app_core_modules_stay_bounded](app_core_modules_stay_bounded.md)
- [agent_tool_modules_stay_bounded](agent_tool_modules_stay_bounded.md)
- [app_rs_ratchet](app_rs_ratchet.md)
- [app_draw_rs_ratchet](app_draw_rs_ratchet.md)
- [app_input_handlers_rs_ratchet](app_input_handlers_rs_ratchet.md)
- [app_memory_context_rs_ratchet](app_memory_context_rs_ratchet.md)
<!-- OMEN:SEE_ALSO:END -->
