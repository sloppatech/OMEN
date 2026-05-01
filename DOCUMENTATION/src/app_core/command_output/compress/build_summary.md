## build_summary

**Syntax:**
```rs
fn build_summary(stdout: &str, stderr: &str, exit_code: Option<i32>) -> String
```

**Description:**
Constructs a formatted summary string containing the execution status (exit code) and condensed summaries of standard output ($\text{stdout}$) and standard error ($\text{stderr}$).

**Parameters:**
- `stdout` — The complete standard output stream captured during execution.
- `stderr` — The complete standard error stream captured during execution.
- `exit_code` — An optional integer representing the process exit status (e.g., 0 for success).

**Returns:**
A single string containing the formatted summary, or "(no output)" if no streams contained data and an explicit exit code was not provided.

**Example:**
```rs
// Successful run with minimal output
let summary = build_summary("Processed successfully.", "", Some(0));
// Returns: "exit: 0 (success)\nstdout: Processed successfully."
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [summarize_stream](summarize_stream.md)
- [CompressedShellOutput](CompressedShellOutput.md)
- [compress_shell_output](compress_shell_output.md)
- [to_artifact](to_artifact.md)
- [is_error_line](is_error_line.md)
- [looks_like_path_listing](looks_like_path_listing.md)
- [dedup_preserve_order](dedup_preserve_order.md)
- [causal_context](causal_context.md)
<!-- OMEN:SEE_ALSO:END -->
