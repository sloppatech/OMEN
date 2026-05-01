## next_pane

**Syntax:**
```rs
pub(super) fn next_pane(&mut self);
```

**Description:**
Cycles the application focus to the next pane in a column-wise (tree-like) order, moving from the Tree view to the Chat/Input area and then to Artifact or Debug panes. The logic handles clamping when navigating past the rightmost available pane based on current layout settings.

**Parameters:**
- None

**Returns:**
This function returns no value (`void`); it modifies the internal focus state of the input handler.

**Example:**
```rs
// Cycles focus from Tree -> Chat/Input -> Artifact/Debug (if visible)
input_handler.next_pane();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_key](handle_key.md)
- [prev_pane](prev_pane.md)
- [pane_up](pane_up.md)
- [pane_down](pane_down.md)
- [copy_focused_content](copy_focused_content.md)
- [handle_chat_history_input](handle_chat_history_input.md)
- [handle_security_input](handle_security_input.md)
<!-- OMEN:SEE_ALSO:END -->
