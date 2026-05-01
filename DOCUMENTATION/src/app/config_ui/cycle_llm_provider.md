## cycle_llm_provider

**Syntax:**
```rs
pub(crate) async fn cycle_llm_provider(&mut self);
```

**Description:**
Cycles the configured LLM provider among `LmStudio`, `Vllm`, and `Hosted` in a fixed sequence. After updating the local configuration, it dispatches an event to notify the registry's command bus of the change.

**Parameters:**
None (instance method on a struct containing `config` and `archon`).

**Example:**
```rs
// Invoke the cycle function within a UI handler or async context
let _ = app_context.cycle_llm_provider().await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [open_config_view](open_config_view.md)
- [close_config_view](close_config_view.md)
- [toggle_bool_field](toggle_bool_field.md)
<!-- OMEN:SEE_ALSO:END -->
