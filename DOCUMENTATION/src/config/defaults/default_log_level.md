## default_log_level

**Syntax:**
```rs
pub(super) fn default_log_level() -> String
```

**Description:**
Returns the default logging severity level for the application configuration. This function ensures a consistent baseline log output of "info" when no explicit level is set by the user.

**Parameters:**
None.

**Returns:**
A `String` containing the value "info".

**Example:**
```rs
// Usage in a configuration builder or initialization sequence
let current_level = default_log_level();
println!("Logging initialized at: {}", current_level); // Outputs: Logging initialized at: info
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default_max_steps](default_max_steps.md)
- [default_embed_context_length](default_embed_context_length.md)
- [default_min_upsert_length](default_min_upsert_length.md)
- [default_kv_cache_offload](default_kv_cache_offload.md)
- [default_context_length](default_context_length.md)
- [default_context_safety_margin](default_context_safety_margin.md)
- [default_context_keep_last_messages](default_context_keep_last_messages.md)
- [default_context_summarize](default_context_summarize.md)
<!-- OMEN:SEE_ALSO:END -->
