## pane_up

**Syntax:**
```rs
pub(super) fn pane_up(&mut self);
```

**Description:**  
Switches focus to the pane located above the current one, based on the application's focus state.

**Parameters:**
- `self` — The mutable reference to the input handler instance whose focus is being changed.

**Example:**
```rs
// Assuming 'handler' is an initialized InputHandler instance:
handler.pane_up(); 
// If focus was Focus::Input, it becomes Focus::Chat.
// If focus was Focus::Debug, it becomes Focus::Artifact.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_key](handle_key.md)
- [next_pane](next_pane.md)
- [prev_pane](prev_pane.md)
- [pane_down](pane_down.md)
- [copy_focused_content](copy_focused_content.md)
- [handle_chat_history_input](handle_chat_history_input.md)
- [handle_security_input](handle_security_input.md)
<!-- OMEN:SEE_ALSO:END -->
