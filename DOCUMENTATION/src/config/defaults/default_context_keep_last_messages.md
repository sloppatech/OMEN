## default_context_keep_last_messages

**Syntax:**
```rs
pub(super) fn default_context_keep_last_messages() -> usize;
```

**Description:**
Returns the default maximum number of messages to retain in a context. This value is used when initializing configuration defaults for message history size.

**Parameters:**
None.

**Returns:**
`usize` — The integer constant `16`, representing the default limit for kept last messages.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default_log_level](default_log_level.md)
- [default_max_steps](default_max_steps.md)
- [default_embed_context_length](default_embed_context_length.md)
- [default_min_upsert_length](default_min_upsert_length.md)
- [default_kv_cache_offload](default_kv_cache_offload.md)
- [default_context_length](default_context_length.md)
- [default_context_safety_margin](default_context_safety_margin.md)
- [default_context_summarize](default_context_summarize.md)
<!-- OMEN:SEE_ALSO:END -->
