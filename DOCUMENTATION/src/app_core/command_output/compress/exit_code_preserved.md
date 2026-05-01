## exit_code_preserved

**Syntax:**
(None)

**Description:**
This function demonstrates how to test that `compress_shell_output` correctly captures and preserves a specified non-zero exit code when simulating shell failure.

**Example:**
```rs
// This test asserts that running compression with an explicit exit code of 1
// results in the output structure containing "exit: 1" and setting result.exit_code to Some(1).
fn exit_code_preserved() {
    let result = compress_shell_output("ok", "", Some(1));
    assert!(result.summary.contains("exit: 1"));
    assert_eq!(result.exit_code, Some(1));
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
