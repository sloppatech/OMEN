## compress_shell_output

**Syntax:**
```rs
fn compress_shell_output(stdout: &str, stderr: &str, exit_code: Option<i32>) -> CompressedShellOutput
```

**Description:**
Combines raw standard output, standard error, and an optional exit code into a structured container that includes derived summary metadata and content hashes. This function prepares the results of a shell command for persistent storage or further analysis.

**Parameters:**
- `stdout` — The raw string content captured from the process's standard output stream.
- `stderr` — The raw string content captured from the process's standard error stream.
- `exit_code` — An optional integer representing the exit code of the executed shell command (e.g., `None` if not available).

**Returns:**
A `CompressedShellOutput` struct containing the original raw outputs, the provided exit code, and newly generated hashes and a summary structure for efficient data lookup.

**Example:**
```rs
let output = compress_shell_output(
    "Operation successful.", 
    None, 
    Some(0)
);
// 'output' now holds all necessary metadata about the command run.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CompressedShellOutput](CompressedShellOutput.md)
- [build_summary](build_summary.md)
- [to_artifact](to_artifact.md)
- [summarize_stream](summarize_stream.md)
- [is_error_line](is_error_line.md)
- [looks_like_path_listing](looks_like_path_listing.md)
- [dedup_preserve_order](dedup_preserve_order.md)
- [causal_context](causal_context.md)
<!-- OMEN:SEE_ALSO:END -->
