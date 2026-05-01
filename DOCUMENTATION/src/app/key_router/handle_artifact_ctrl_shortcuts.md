## handle_artifact_ctrl_shortcuts

**Syntax:**
```rs
fn handle_artifact_ctrl_shortcuts(app: &mut App, key: KeyEvent) -> bool;
```

**Description:**
Processes control shortcut keys when the application focus is on an artifact. It returns `true` if a recognized shortcut was handled, otherwise `false`.

**Parameters:**
- `app` — A mutable reference to the current application state.
- `key` — The key event containing the pressed key and modifiers.

**Returns:**
`true` if the key event corresponds to a valid artifact control shortcut; `false` otherwise.

**Example:**
```rs
// Simulate handling Ctrl+S in an artifact context
let mut app = App::new();
app.focus = Focus::Artifact;
let key = KeyEvent { code: KeyCode::Char('s'), modifiers: KeyModifiers::CONTROL, .. };

if handle_artifact_ctrl_shortcuts(&mut app, key) {
    // Shortcut handled successfully
} else {
    // No matching shortcut found or focus is incorrect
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
