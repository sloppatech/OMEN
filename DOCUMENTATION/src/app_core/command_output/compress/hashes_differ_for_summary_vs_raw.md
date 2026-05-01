## hashes_differ_for_summary_vs_raw

**Syntax:**
```rs
fn hashes_differ_for_summary_vs_raw()
```

**Description:**
This internal validation routine asserts that compressing and summarizing content results in a hash different from the original raw content hash, ensuring that summary processing modifies the data sufficiently.

**Parameters:**
None

**Returns:**
(void)

**Example:**
```rs
// Asserts that the hash derived from the raw output does not match 
// the hash derived from the compressed/summarized version.
let result = compress_shell_output("some output", "", Some(0));
assert_ne!(result.raw_content_hash, result.summary_content_hash);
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
