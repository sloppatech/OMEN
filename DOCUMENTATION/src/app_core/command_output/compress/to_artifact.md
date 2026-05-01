## to_artifact

**Syntax:**
```rs
to_artifact(source: impl Into<String>, compressed: CompressedShellOutput, prefer_compressed: bool) -> ContextArtifact
```

**Description:**
Creates a `ContextArtifact` from shell output data. It determines whether to use the summarized or raw content based on the `prefer_compressed` flag.

**Parameters:**
- `source` — A string providing the source name or context for the artifact.
- `compressed` — The structure containing the raw and summary outputs of the command execution.
- `prefer_compressed` — If true, the resulting artifact uses the summarized content; otherwise, it uses the full raw stdout/stderr concatenation.

**Returns:**
A fully initialized `ContextArtifact` ready for inclusion in a context report, including provenance and basis hash.

**Example:**
```rs
let compressed_data = CompressedShellOutput { /* ... */ };
let artifact = to_artifact("my_command", compressed_data, true);
// 'artifact' is now a ContextArtifact containing the summary data.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CompressedShellOutput](CompressedShellOutput.md)
- [compress_shell_output](compress_shell_output.md)
- [build_summary](build_summary.md)
- [summarize_stream](summarize_stream.md)
- [is_error_line](is_error_line.md)
- [looks_like_path_listing](looks_like_path_listing.md)
- [dedup_preserve_order](dedup_preserve_order.md)
- [causal_context](causal_context.md)
<!-- OMEN:SEE_ALSO:END -->
