## summarize_stream

**Syntax:**
```rs
fn summarize_stream(text: &str, label: &str) -> String
```

**Description:**
Processes a raw stream of text output and generates a formatted summary string that highlights key metrics, errors, or file listings while collapsing redundant information.

**Parameters:**
- `text` — The multi-line string content (the application output stream) to be summarized.
- `label` — A descriptive label used in the header of the summary (e.g., "Output Stream").

**Returns:**
A formatted `String` containing the comprehensive summary report based on the input text's content and structure.

**Example:**
```rs
// Summarizes a stream with many path listings:
let output = summarize_stream("file1\nfile2\nfile3\n...", "File Structure");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [is_error_line](is_error_line.md)
- [looks_like_path_listing](looks_like_path_listing.md)
- [dedup_preserve_order](dedup_preserve_order.md)
- [causal_context](causal_context.md)
- [CompressedShellOutput](CompressedShellOutput.md)
- [compress_shell_output](compress_shell_output.md)
- [to_artifact](to_artifact.md)
- [build_summary](build_summary.md)
<!-- OMEN:SEE_ALSO:END -->
