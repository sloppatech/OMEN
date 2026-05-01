## choose_max_file_chars

**Syntax:**
```rs
fn choose_max_file_chars(cfg: &crate::config::ContextPipelineConfig, file_count: usize) -> usize
```

**Description:**
Calculates the maximum number of characters allowed per file based on configuration settings and the total file count. It enforces hard caps between 500 and 200,000 characters, or dynamically scales the limit if auto-tuning is enabled.

**Parameters:**
- `cfg` — Reference to the context pipeline configuration containing max character limits, auto-tune flags, and token budget estimates.
- `file_count` — The total number of files being processed; used to distribute the character budget evenly.

**Returns:**
The calculated maximum character limit per file, clamped between 500 characters and the configured hard cap (or estimated per-file budget if auto-tuning is active).

**Example:**
```rs
// If auto_tune_max_file_chars is false or file_count is 0, returns the capped max_file_chars value.
let limit = choose_max_file_chars(&pipeline_cfg, 10);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [parse_representation](parse_representation.md)
- [parse_scp_hash](parse_scp_hash.md)
- [parse_codebase_search_paths](parse_codebase_search_paths.md)
- [estimate_tokens_from_chars](estimate_tokens_from_chars.md)
- [BuiltStructuredContext](BuiltStructuredContext.md)
- [ScpPlanItem](ScpPlanItem.md)
- [ScpSupplementBlock](ScpSupplementBlock.md)
- [sanitize_for_filename](sanitize_for_filename.md)
<!-- OMEN:SEE_ALSO:END -->
