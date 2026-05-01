## error_lines_surfaced

**Syntax:**
```rs
fn error_lines_surfaced()
```

**Description:**
This function serves as an integration test demonstrating how `compress_shell_output` processes and deduplicates multiple occurrences of the same error message within standard error output (`stderr`).

**Parameters:**
None

**Returns:**
None

**Example:**
```rs
fn error_lines_surfaced() {
    let stderr = "error: type mismatch\nerror: type mismatch\nsome noise\nerror: other issue";
    // Compresses the shell output, expecting deduplication.
    let result = compress_shell_output("", stderr, Some(1));
    assert!(result.summary.contains("unique error"));

    // Verifies that "type mismatch" is counted only once after compression.
    let count = result.summary.matches("type mismatch").count();
    assert_eq!(count, 1);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [compress_shell_output](compress_shell_output.md)
- [CompressedShellOutput](CompressedShellOutput.md)
- [to_artifact](to_artifact.md)
- [build_summary](build_summary.md)
- [summarize_stream](summarize_stream.md)
- [is_error_line](is_error_line.md)
- [looks_like_path_listing](looks_like_path_listing.md)
- [dedup_preserve_order](dedup_preserve_order.md)
<!-- OMEN:SEE_ALSO:END -->
