## default_max_steps

**Syntax:**
```rs
pub(super) fn default_max_steps() -> usize;
```

**Description:**
Returns the configured default value for the maximum number of steps allowed in operations.

**Returns:**
A `usize` constant representing the step limit (50).

**Example:**
```rs
let max = default_max_steps(); // Value is 50
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default_log_level](default_log_level.md)
- [default_embed_context_length](default_embed_context_length.md)
- [default_min_upsert_length](default_min_upsert_length.md)
- [default_kv_cache_offload](default_kv_cache_offload.md)
- [default_context_length](default_context_length.md)
- [default_context_safety_margin](default_context_safety_margin.md)
- [default_context_keep_last_messages](default_context_keep_last_messages.md)
- [default_context_summarize](default_context_summarize.md)
<!-- OMEN:SEE_ALSO:END -->
