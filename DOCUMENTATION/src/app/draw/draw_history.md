## draw_history

**Syntax:**
```rs
fn draw_history(&mut self, area: Rect, frame: &mut Frame)
```

**Description:**
Renders the chat history content within a specified UI area by updating the input pane cache and delegating to the generic history renderer. It utilizes current state variables like scroll position, cursor location, and selection to display the text correctly.

**Parameters:**
- `area` — The rectangular region where the history will be rendered on the screen.
- `frame` — A mutable reference to the frame buffer used for drawing operations.

**Example:**
```rs
// Minimal usage example within a component implementation
fn handle_ui_update(&mut self, area: Rect, frame: &mut Frame) {
    self.draw_history(area, frame);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LineKind](LineKind.md)
- [draw](draw.md)
- [draw_main_content](draw_main_content.md)
- [draw_center_content](draw_center_content.md)
- [draw_right_content](draw_right_content.md)
- [draw_overlays](draw_overlays.md)
- [draw_tool_prompt](draw_tool_prompt.md)
- [draw_unload_prompt](draw_unload_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
