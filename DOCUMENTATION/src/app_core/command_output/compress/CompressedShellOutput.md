## CompressedShellOutput

**Syntax:**
```rs
pub struct CompressedShellOutput {
    summary: String,
    raw_stdout: String,
    raw_stderr: String,
    exit_code: Option<i32>,
    raw_content_hash: String,
    summary_content_hash: String,
}
```

**Description:**
Represents the structured output of a shell command execution after compression and summarization. This structure holds both the model-readable summary and the full raw content for auditing purposes.

**Parameters:**
(N/A - Data Structure)

**Returns:**
(N/A - Data Structure)

**Example:**
```rs
let output = CompressedShellOutput {
    summary: "Command ran successfully.".to_string(),
    raw_stdout: "Actual stdout data...".to_string(),
    raw_stderr: "".to_string(),
    exit_code: Some(0),
    raw_content_hash: "abcdef123456".to_string(),
    summary_content_hash: "xyz987654321".to_string(),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [compress_shell_output](compress_shell_output.md)
- [to_artifact](to_artifact.md)
- [build_summary](build_summary.md)
- [summarize_stream](summarize_stream.md)
- [is_error_line](is_error_line.md)
- [looks_like_path_listing](looks_like_path_listing.md)
- [dedup_preserve_order](dedup_preserve_order.md)
- [causal_context](causal_context.md)
<!-- OMEN:SEE_ALSO:END -->
