## handle_pending_model_change

**Syntax:**
```rs
async fn handle_pending_model_change(app: &mut App, key: KeyEvent) -> bool
```

**Description:**
Processes keyboard events to navigate or confirm a pending model change overlay. Returns `true` if the event was handled and consumed by this function.

**Parameters:**
- `app` — The mutable application state containing model configuration and command dispatching capabilities.
- `key` — The current input key event, containing the key code and modifiers for navigation or selection actions.

**Returns:**
Boolean indicating whether a pending change was active and the input was processed (`true`). Returns `false` if no pending change existed.

**Example:**
```rs
// Triggering confirmation of a model switch via Enter key
let handled = handle_pending_model_change(&mut app, enter_key).await;
if handled {
    // Model prompt is now cleared and new model loading initiated
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_key](handle_key.md)
- [handle_sessions_overlay](handle_sessions_overlay.md)
- [handle_mcp_servers_overlay](handle_mcp_servers_overlay.md)
- [handle_generation_interrupt](handle_generation_interrupt.md)
- [handle_host_input](handle_host_input.md)
- [handle_docs_ingest_input](handle_docs_ingest_input.md)
<!-- OMEN:SEE_ALSO:END -->
