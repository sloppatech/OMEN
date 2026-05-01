## is_error_line

**Syntax:**
```rs
fn is_error_line(line: &str) -> bool
```

**Description:**
Checks if a given string line contains common keywords or patterns indicating an error, failure, or warning message.

**Parameters:**
- `line` — The input string (line of text) to check for error indicators.

**Returns:**
A boolean value (`true`) if the line matches any known error pattern, otherwise (`false`).

**Example:**
```rs
let log_entry = "ERROR: File not found.";
if is_error_line(log_entry) {
    // Handle error logging
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CompressedShellOutput](CompressedShellOutput.md)
- [compress_shell_output](compress_shell_output.md)
- [to_artifact](to_artifact.md)
- [build_summary](build_summary.md)
- [summarize_stream](summarize_stream.md)
- [looks_like_path_listing](looks_like_path_listing.md)
- [dedup_preserve_order](dedup_preserve_order.md)
- [causal_context](causal_context.md)
<!-- OMEN:SEE_ALSO:END -->
