## handle_tool_confirm_overlay

**Syntax:**
```rs
async fn handle_tool_confirm_overlay(app: &mut App, key: KeyEvent) -> bool
```

**Description:**
Processes input events when a tool confirmation overlay is active, managing selection navigation or executing tool decision commands based on the current state.

**Parameters:**
- `app` — Mutable reference to the application state containing pending tool calls and index tracking.
- `key` — The key event triggering the action (arrow keys for navigation or specific keys for decisions).

**Returns:**
True if a pending tool call exists and was processed; otherwise false if no overlay context is active.

**Example:**
```rs
// Called within async key routing logic
let handled = handle_tool_confirm_overlay(&mut app, current_key).await;
if !handled { return false; }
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
