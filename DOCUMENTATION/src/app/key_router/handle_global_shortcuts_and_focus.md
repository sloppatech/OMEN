## handle_global_shortcuts_and_focus

**Syntax:**
```rs
async fn handle_global_shortcuts_and_focus(app: &mut App, key: KeyEvent) -> bool
```

**Description:**
Processes global keyboard shortcuts and routes keystrokes to the currently focused UI component. Returns `true` if the key was handled and should stop further propagation, or `false` otherwise.

**Parameters:**
- `app` — A mutable reference to the application state used for updating focus, publishing events, and executing actions.
- `key` — The `KeyEvent` representing the pressed key, including its code (e.g., 'c', 'q') and modifiers (e.g., `CONTROL`, `Esc`).

**Returns:**
A boolean indicating whether the event was consumed by a handler (`true`) or if it should be ignored/propagated further (`false`).

**Example:**
```rs
// Trigger the quit sequence via Ctrl+Q
let key = KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL);
if handle_global_shortcuts_and_focus(&mut app, key).await {
    // The application will now exit if `should_quit` was set by the handler.
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_host_input](handle_host_input.md)
- [handle_docs_ingest_input](handle_docs_ingest_input.md)
- [handle_key](handle_key.md)
- [handle_sessions_overlay](handle_sessions_overlay.md)
- [handle_mcp_servers_overlay](handle_mcp_servers_overlay.md)
- [handle_pending_model_change](handle_pending_model_change.md)
<!-- OMEN:SEE_ALSO:END -->
