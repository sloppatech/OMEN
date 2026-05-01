## handle_docs_ingest_input

**Syntax:**
```rs
async fn handle_docs_ingest_input(app: &mut App, key: KeyEvent) -> bool
```

**Description:**
Routes a key event to the document ingestion handler only when the application focus is set to `DocsIngest`. It returns false if the current focus does not match, otherwise delegates to the app's internal handler.

**Parameters:**
- `app` — A mutable reference to the application state (`App`).
- `key` — The key event (`KeyEvent`) to process.

**Returns:**
Returns `true` if the input was processed by the ingestion logic, or `false` if the focus check failed.

**Example:**
```rs
// Minimal usage within a key handler loop
let result = handle_docs_ingest_input(&mut app_state, current_key).await;
if !result {
    // Handle other input modes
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
