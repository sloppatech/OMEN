## handle_ctrl_k_prefix

**Syntax:**
```rs
async fn handle_ctrl_k_prefix(app: &mut App, code: KeyCode) -> bool
```

**Description:**
Checks if the `ctrl-k` prefix state is active in the application. If so, it processes the specific key code and clears the prefix flag; otherwise, it returns false immediately.

**Parameters:**
- `app` — A mutable reference to the current application instance, used to access state and handle the key event.
- `code` — The `KeyCode` representing the user input received after the initial `ctrl-k` sequence.

**Returns:**
`true` if the prefix was active and the subsequent action was handled; `false` if the prefix was not set.

**Example:**
```rs
// Usage within a key router handler
if await handle_ctrl_k_prefix(&mut app, KeyCode::Char('c')) {
    // Key sequence completed successfully
} else {
    // Prefix not active or handled elsewhere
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
