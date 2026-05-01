## handle_tree_input

**Syntax:**
```rs
pub(super) fn handle_tree_input(&mut self, key: KeyEvent)
```

**Description:**
Delegates keyboard event handling for tree structures to the parent `tree_input` module implementation.

**Parameters:**
- `self` — mutable reference to the current instance managing input state.
- `key` — the specific key event data received from the user interface.

**Example:**
```rs
// Invoked during the main event loop when tree-specific keys are detected
this.handle_tree_input(key_event);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_key](handle_key.md)
- [next_pane](next_pane.md)
- [prev_pane](prev_pane.md)
- [pane_up](pane_up.md)
- [pane_down](pane_down.md)
- [copy_focused_content](copy_focused_content.md)
- [handle_chat_history_input](handle_chat_history_input.md)
<!-- OMEN:SEE_ALSO:END -->
