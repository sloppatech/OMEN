## handle_paste

**Syntax:**
```rs
pub async fn handle_paste(&mut self, text: &str)
```

**Description:**
Handles incoming pasted text if the current application focus is set to an input field. This method delegates the actual processing to `handle_paste_input`.

**Parameters:**
- `text` — A string slice containing the text that was pasted into the application.

**Returns:**
None (The function performs asynchronous actions).

**Example:**
```rs
// Assume 'self' is an instance of the handler struct
await self.handle_paste("Some copied content");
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
