## handle_host_input

**Syntax:**
```rs
async fn handle_host_input(app: &mut App, key: KeyEvent) -> bool
```

**Description:**
Processes a keyboard event if the application focus is currently set to Host Input; otherwise, it returns immediately. It delegates the actual input handling logic to `app.handle_host_input` and indicates whether processing occurred.

**Parameters:**
- `app` — A mutable reference to the current application state (`App`) used to manage focus and handle the key event.
- `key` — The specific keyboard event (`KeyEvent`) received from the host that needs processing.

**Returns:**
- `true` if the input was processed (focus was on Host Input); `false` if the focus did not match, indicating no action was taken.

**Example:**
```rs
// Minimal usage example within a key routing loop
let result = handle_host_input(&mut app, key_event).await;
if !result {
    // Fallback to other handlers or ignore input
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_key](handle_key.md)
- [handle_sessions_overlay](handle_sessions_overlay.md)
- [handle_mcp_servers_overlay](handle_mcp_servers_overlay.md)
- [handle_pending_model_change](handle_pending_model_change.md)
- [handle_generation_interrupt](handle_generation_interrupt.md)
- [handle_docs_ingest_input](handle_docs_ingest_input.md)
<!-- OMEN:SEE_ALSO:END -->
