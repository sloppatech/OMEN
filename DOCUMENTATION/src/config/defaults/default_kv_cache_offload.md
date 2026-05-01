## default_kv_cache_offload

**Syntax:**
```rs
pub(super) fn default_kv_cache_offload() -> bool
```

**Description:**
Provides the default configuration value for enabling KV cache offloading. Returns `true` to enable the feature by default.

**Parameters:**
None.

**Returns:**
- `bool` — Always returns `true`.

**Example:**
```rs
// Usage in a configuration struct initialization
let config = Config {
    kv_cache_offload: default_kv_cache_offload(),
    ..Default::default()
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default_log_level](default_log_level.md)
- [default_max_steps](default_max_steps.md)
- [default_embed_context_length](default_embed_context_length.md)
- [default_min_upsert_length](default_min_upsert_length.md)
- [default_context_length](default_context_length.md)
- [default_context_safety_margin](default_context_safety_margin.md)
- [default_context_keep_last_messages](default_context_keep_last_messages.md)
- [default_context_summarize](default_context_summarize.md)
<!-- OMEN:SEE_ALSO:END -->
