## handle_ctrl_pane_navigation

**Syntax:**
```rs
fn handle_ctrl_pane_navigation(app: &mut App, key: KeyEvent) -> bool;
```

**Description:**
Processes control-key combinations to navigate between UI panes or toggle specific views within the application. Returns `true` if a navigation action was handled and consumed by the function, otherwise returns `false`.

**Parameters:**
- `app` — A mutable reference to the application state used to trigger pane switching methods (e.g., `prev_pane`, `next_pane`).
- `key` — The `KeyEvent` representing the input, expected to contain the Control modifier for navigation commands.

**Returns:**
`true` if the key combination triggered a pane change or toggle; `false` if no action was taken or if the input did not include the required Control modifier (or was a legacy command passed through).

**Example:**
```rs
// Simulating a user pressing Ctrl+Left to move to the previous pane
let mut app = App::new();
let key_event = KeyEvent { code: KeyCode::Left, modifiers: KeyModifiers::CONTROL };

if handle_ctrl_pane_navigation(&mut app, key_event) {
    // Pane navigation handled successfully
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
