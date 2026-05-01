## default_context_length

**Syntax:**
```rs
fn default_context_length() -> usize
```

**Description:**
Returns the default maximum context length for model interactions, set to 4096 tokens. This function is used to initialize configuration parameters when no specific value is provided by the user.

**Parameters:**
None.

**Returns:**
The constant integer `4096`, representing the default token limit for the context window.

**Example:**
```rs
// Usage in a configuration initializer
let max_tokens = config.context_length.unwrap_or_else(default_context_length);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default_log_level](default_log_level.md)
- [default_max_steps](default_max_steps.md)
- [default_embed_context_length](default_embed_context_length.md)
- [default_min_upsert_length](default_min_upsert_length.md)
- [default_kv_cache_offload](default_kv_cache_offload.md)
- [default_context_safety_margin](default_context_safety_margin.md)
- [default_context_keep_last_messages](default_context_keep_last_messages.md)
- [default_context_summarize](default_context_summarize.md)
<!-- OMEN:SEE_ALSO:END -->
