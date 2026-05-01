## causal_context

**Syntax:**
```rs
fn causal_context<'a>(all_lines: &[&'a str], error_lines: &[&'a str], radius: usize) -> Vec<&'a str>
```

**Description:**
Extracts a focused context window of non-error lines surrounding specified failure points. This function identifies the textual context believed to have caused an error, limiting repetition in the output stream.

**Parameters:**
- `all_lines` — A slice containing all lines from the full source text buffer.
- `error_lines` — A slice containing the specific line contents that are reported as errors.
- `radius` — The number of lines (context window size) to look backward and forward from each error line.

**Returns:**
A vector (`Vec<&'a str>`) containing strings representing non-error context lines found near the specified failures, capped by a repetition threshold.

**Example:**
```rs
let all = &["Line 1", "ERROR: Bad data", "Line 3", "Another error"];
let errors = &["ERROR: Bad data", "Another error"];

// Finds context for each error line within a radius of 2
let context = causal_context(all, errors, 2);

// context will contain ["Line 1", "Line 3"] (and potentially more if the threshold allows)
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CompressedShellOutput](CompressedShellOutput.md)
- [compress_shell_output](compress_shell_output.md)
- [to_artifact](to_artifact.md)
- [build_summary](build_summary.md)
- [summarize_stream](summarize_stream.md)
- [is_error_line](is_error_line.md)
- [looks_like_path_listing](looks_like_path_listing.md)
- [dedup_preserve_order](dedup_preserve_order.md)
<!-- OMEN:SEE_ALSO:END -->
