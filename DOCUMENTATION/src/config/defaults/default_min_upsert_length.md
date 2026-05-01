## default_min_upsert_length

**Syntax:**
```rs
pub(super) fn default_min_upsert_length() -> usize
```

**Description:**
Returns the default minimum length threshold used for upsert operations.

**Returns:**
The constant integer value 20.

**Example:**
```rs
let min_len = config::defaults::default_min_upsert_length();
// min_len == 20
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default_log_level](default_log_level.md)
- [default_max_steps](default_max_steps.md)
- [default_embed_context_length](default_embed_context_length.md)
- [default_kv_cache_offload](default_kv_cache_offload.md)
- [default_context_length](default_context_length.md)
- [default_context_safety_margin](default_context_safety_margin.md)
- [default_context_keep_last_messages](default_context_keep_last_messages.md)
- [default_context_summarize](default_context_summarize.md)
<!-- OMEN:SEE_ALSO:END -->
