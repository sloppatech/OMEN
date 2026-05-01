## pane_down

**Syntax:**
```rs
pub(super) fn pane_down(&mut self);
```

**Description:**
Moves the focus to the next UI component in a downward sequence. It transitions from Chat to Input, or from Artifact to Debug (if debug mode is enabled).

**Parameters:**
- None.

**Example:**
```rs
handler.pane_down();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_key](handle_key.md)
- [next_pane](next_pane.md)
- [prev_pane](prev_pane.md)
- [pane_up](pane_up.md)
- [copy_focused_content](copy_focused_content.md)
- [handle_chat_history_input](handle_chat_history_input.md)
- [handle_security_input](handle_security_input.md)
<!-- OMEN:SEE_ALSO:END -->
