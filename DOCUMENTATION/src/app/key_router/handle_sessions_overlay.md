## handle_sessions_overlay

**Syntax:**
```rs
async fn handle_sessions_overlay(app: &mut App, key: KeyEvent) -> bool
```

**Description:**
Processes keyboard events specifically for the sessions overlay pane within the application UI. It routes input to navigation, session selection, or deletion workflows based on the current state of the session list (normal, delete mode, or confirmation). Returns true if the event was handled by this pane.

**Parameters:**
- `app` — Mutable reference to the global application state, providing access to UI layout and session list data structures.
- `key` — The input key event received from the keyboard handler.

**Returns:**
Boolean value indicating whether the sessions overlay was visible and processed the key (true) or ignored it (false).

**Example:**
```rs
// Called during the main key router loop when focus is on Sessions pane
if !handle_sessions_overlay(&mut app, event.key).await {
    // Propagate to other handlers if not handled here
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_key](handle_key.md)
- [handle_mcp_servers_overlay](handle_mcp_servers_overlay.md)
- [handle_pending_model_change](handle_pending_model_change.md)
- [handle_generation_interrupt](handle_generation_interrupt.md)
- [handle_host_input](handle_host_input.md)
- [handle_docs_ingest_input](handle_docs_ingest_input.md)
<!-- OMEN:SEE_ALSO:END -->
