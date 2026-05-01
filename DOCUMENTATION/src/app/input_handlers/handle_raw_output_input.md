## handle_raw_output_input

**Syntax:**
```rs
pub(super) fn handle_raw_output_input(&mut self, key: KeyEvent)
```

**Description:**
Processes navigation `KeyEvent` inputs to adjust the debug view scroll position and toggle autoscroll state. It disables autoscroll upon receiving Up, Down, PageUp, PageDown, or Home keys, then updates the scroll offset accordingly for each specific key code.

**Parameters:**
- `key` — The incoming keyboard event containing the navigation key code (e.g., Up, Down, End).

**Example:**
```rs
// Simulate pressing PageDown to scroll down by 10 lines
let mut app = App::new();
app.handle_raw_output_input(KeyEvent { code: KeyCode::PageDown });
// `app.debug_state.scroll` is now increased by 10 (or saturates at max)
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
