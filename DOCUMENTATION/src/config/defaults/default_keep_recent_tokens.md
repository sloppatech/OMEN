## default_keep_recent_tokens

**Syntax:**
```rs
pub(super) fn default_keep_recent_tokens() -> usize;
```

**Description:**
Returns the default configuration value for keeping recent tokens, which is set to 0. This indicates that by default, no recent tokens are retained unless explicitly configured otherwise.

**Parameters:**
- None

**Returns:**
`usize` — The number of recent tokens to keep (currently always returns `0`).

**Example:**
```rs
// Usage example: obtaining the default value via a config struct field
let count = Config::default_keep_recent_tokens();
assert_eq!(count, 0);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default_log_level](default_log_level.md)
- [default_max_steps](default_max_steps.md)
- [default_embed_context_length](default_embed_context_length.md)
- [default_min_upsert_length](default_min_upsert_length.md)
- [default_kv_cache_offload](default_kv_cache_offload.md)
- [default_context_length](default_context_length.md)
- [default_context_safety_margin](default_context_safety_margin.md)
- [default_context_keep_last_messages](default_context_keep_last_messages.md)
<!-- OMEN:SEE_ALSO:END -->
