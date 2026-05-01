## handle_key

**Syntax:**
```rs
pub async fn handle_key(&mut self, key: KeyEvent);
```

**Description:**
Delegates the provided keyboard event to the global `key_router` for processing. This method acts as a wrapper that forwards the key handling logic asynchronously.

**Parameters:**
- `key` — The `KeyEvent` received from the input source to be processed by the router.

**Example:**
```rs
// Minimal usage within a component implementing this method
async fn on_key_press(&mut self, event: KeyEvent) {
    self.handle_key(event).await;
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [next_pane](next_pane.md)
- [prev_pane](prev_pane.md)
- [pane_up](pane_up.md)
- [pane_down](pane_down.md)
- [copy_focused_content](copy_focused_content.md)
- [handle_chat_history_input](handle_chat_history_input.md)
- [handle_security_input](handle_security_input.md)
<!-- OMEN:SEE_ALSO:END -->
