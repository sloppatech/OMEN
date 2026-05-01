## copy_focused_content

**Syntax:**
```rs
pub(super) fn copy_focused_content(&mut self)
```

**Description:**
Copies the currently selected or full content from the focused pane (Chat, Artifact, or Tree view) to the system clipboard. If no text is selected in the Chat or Artifact panes, it defaults to copying the entire available content for that pane.

**Parameters:**
- None

**Returns:**
None (void function; modifies `self.clipboard` internally).

**Example:**
```rs
// Example usage within a handler:
if let Some(ref mut input) = &mut app_state.input_handlers {
    input.copy_focused_content();
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_key](handle_key.md)
- [next_pane](next_pane.md)
- [prev_pane](prev_pane.md)
- [pane_up](pane_up.md)
- [pane_down](pane_down.md)
- [handle_chat_history_input](handle_chat_history_input.md)
- [handle_security_input](handle_security_input.md)
<!-- OMEN:SEE_ALSO:END -->
