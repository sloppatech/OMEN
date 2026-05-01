## default_embed_context_length

**Syntax:**
```rs
pub(super) fn default_embed_context_length() -> usize
```

**Description:**
Returns the configured default length for embedded contexts when no specific value is set during initialization.

**Returns:**
A `usize` constant with a value of 2048, defining the standard context capacity limit.

**Example:**
```rs
let max_context = default_embed_context_length(); // returns 2048
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default_log_level](default_log_level.md)
- [default_max_steps](default_max_steps.md)
- [default_min_upsert_length](default_min_upsert_length.md)
- [default_kv_cache_offload](default_kv_cache_offload.md)
- [default_context_length](default_context_length.md)
- [default_context_safety_margin](default_context_safety_margin.md)
- [default_context_keep_last_messages](default_context_keep_last_messages.md)
- [default_context_summarize](default_context_summarize.md)
<!-- OMEN:SEE_ALSO:END -->
