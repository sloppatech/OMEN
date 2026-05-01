## prev_pane

**Syntax:**
```rs
pub(super) fn prev_pane(&mut self);
```

**Description:**
Shifts focus to the previous pane in a column-wise order, navigating from Artifact/Debug back through the Chat/Input area to the Tree view. It handles clamping logic when attempting to move left of the currently visible columns.

**Parameters:**
- None

**Example:**
```rs
// Simulate moving focus backward in the layout
handler.prev_pane();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_key](handle_key.md)
- [next_pane](next_pane.md)
- [pane_up](pane_up.md)
- [pane_down](pane_down.md)
- [copy_focused_content](copy_focused_content.md)
- [handle_chat_history_input](handle_chat_history_input.md)
- [handle_security_input](handle_security_input.md)
<!-- OMEN:SEE_ALSO:END -->
