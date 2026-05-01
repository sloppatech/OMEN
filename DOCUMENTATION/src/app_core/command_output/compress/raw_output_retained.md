## raw_output_retained

**Syntax:**
```rs
fn raw_output_retained()
```

**Description:**
This function serves as a unit test to verify that calling `compress_shell_output` correctly preserves the original content of both standard output and standard error streams before any compression or processing occurs.

**Parameters:**
None

**Returns:**
None

**Example:**
```rs
// Tests if raw stdout and stderr are maintained after compression
raw_output_retained();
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
