## toggle_bool_field

**Syntax:**
```rs
pub(crate) async fn toggle_bool_field(&mut self, field: ConfigFieldId)
```

**Description:**
Toggles the boolean state of a specified configuration field and triggers any necessary side effects, such as updating UI panes or synchronizing external services. The method handles LLM settings, UI visibility toggles, security options, and feature flags like vector DB or web support.

**Parameters:**
- `field` — An enum variant (`ConfigFieldId`) identifying which configuration setting to toggle (e.g., LLM reasoning mode, UI pane visibility, or security constraints).

**Returns:**
This function is asynchronous and returns a future that completes upon updating the state; it does not return a value.

**Example:**
```rs
// Toggle the visibility of the Tree pane in the UI
app.toggle_bool_field(ConfigFieldId::UiShowTree).await;

// Enable LLM reasoning mode
app.toggle_bool_field(ConfigFieldId::LlmReasoning).await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [open_config_view](open_config_view.md)
- [close_config_view](close_config_view.md)
- [recompute_restart_required](recompute_restart_required.md)
<!-- OMEN:SEE_ALSO:END -->
