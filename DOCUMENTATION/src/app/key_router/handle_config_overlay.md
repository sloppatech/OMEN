## handle_config_overlay

**Syntax:**
```rs
async fn handle_config_overlay(app: &mut App, key: KeyEvent) -> bool
```

**Description:**
Processes a key event only if the configuration overlay is currently visible. Returns `true` if the input was handled (overlay active), otherwise returns `false`.

**Parameters:**
- `app` — A mutable reference to the application state containing layout and pane configuration.
- `key` — The `KeyEvent` representing the user's key press to be processed by the config handler.

**Returns:**
`true` if the overlay was active and input was passed to `handle_config_input`, otherwise `false`.

**Example:**
```rs
// Minimal usage in a key event loop
let is_handled = handle_config_overlay(&mut app, key_event).await;
if !is_handled {
    // Fallback to normal navigation handling
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_key](handle_key.md)
- [handle_sessions_overlay](handle_sessions_overlay.md)
- [handle_mcp_servers_overlay](handle_mcp_servers_overlay.md)
- [handle_pending_model_change](handle_pending_model_change.md)
- [handle_generation_interrupt](handle_generation_interrupt.md)
- [handle_host_input](handle_host_input.md)
<!-- OMEN:SEE_ALSO:END -->
