## handle_security_overlay

**Syntax:**
```rs
fn handle_security_overlay(app: &mut App, key: KeyEvent) -> bool
```

**Description:**
Processes keyboard input events for the security settings overlay pane. Handles navigation cursors, configuration toggles (confirmation, CWD restriction), and command list editing or deletion while the pane is visible. Returns `false` if the overlay is not currently shown or the key event is ignored.

**Parameters:**
- `app` — Mutable reference to the application state containing configuration flags and UI settings.
- `key` — The input event representing a key press (e.g., navigation, confirmation, text entry).

**Returns:**
True if the overlay was active and processed the key; otherwise false.

**Example:**
```rs
// Used within a key routing loop to intercept security-specific keys
if handle_security_overlay(&mut app, event.key) {
    // Key consumed by security overlay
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
