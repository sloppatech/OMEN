## handle_chat_history_input

**Syntax:**
```rs
pub(super) fn handle_chat_history_input(&mut self, key: KeyEvent);
```

**Description:**
Processes `KeyEvent` input for the chat history pane, managing auto-scroll state and updating cursor/selection based on text selection logic.

**Parameters:**
- `key` — The `KeyEvent` being processed to determine scrolling behavior or text modifications.

**Example:**
```rs
// Triggered internally by the application's main loop when a key is pressed in the chat pane
app.handle_chat_history_input(key_event);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_key](handle_key.md)
- [next_pane](next_pane.md)
- [prev_pane](prev_pane.md)
- [pane_up](pane_up.md)
- [pane_down](pane_down.md)
- [copy_focused_content](copy_focused_content.md)
- [handle_security_input](handle_security_input.md)
<!-- OMEN:SEE_ALSO:END -->
