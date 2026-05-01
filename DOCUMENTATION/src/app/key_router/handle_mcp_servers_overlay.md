## handle_mcp_servers_overlay

**Syntax:**
```rs
fn handle_mcp_servers_overlay(app: &mut App, key: KeyEvent) -> bool;
```

**Description:**
Processes input events to control the MCP servers overlay pane, handling navigation between servers and connection state changes. It delegates core input logic to `handle_mcp_servers_input` and executes actions like moving the cursor or spawning async tasks for server connections.

**Parameters:**
- `app` — A mutable reference to the application state containing UI layout, focus management, and the MCP manager instance.
- `key` — The key event triggering the action within the overlay context.

**Returns:**
`true` if the key event was handled by this function; otherwise `false` (returned early if the pane is not visible).

**Example:**
```rs
// Simulating a cursor down event while the MCP overlay is active
let mut app = App::new();
app.pane_layout.show_mcp_servers = true;
app.ui_state.mcp_servers = vec![Server { name: "server1".to_string() }, Server { name: "server2".to_string() }];

// Trigger the handler with a down arrow key (assuming code mapping)
let _handled = handle_mcp_servers_overlay(&mut app, KeyEvent::new(KeyCode::Down)); 
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_key](handle_key.md)
- [handle_sessions_overlay](handle_sessions_overlay.md)
- [handle_pending_model_change](handle_pending_model_change.md)
- [handle_generation_interrupt](handle_generation_interrupt.md)
- [handle_host_input](handle_host_input.md)
- [handle_docs_ingest_input](handle_docs_ingest_input.md)
<!-- OMEN:SEE_ALSO:END -->
