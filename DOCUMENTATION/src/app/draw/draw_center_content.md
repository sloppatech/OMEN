## draw_center_content

**Syntax:**
```rs
fn draw_center_content(&mut self, area: Rect, frame: &mut Frame)
```

**Description:**
Calculates the layout for the center pane and renders both the history log and the input buffer within their respective allocated areas.

**Parameters:**
- `area` — The `Rect` defining the total available space for the center content.
- `frame` — A mutable reference to the TUI frame used for rendering operations.

**Example:**
```rs
// Called internally by the main render loop when updating the center pane state.
self.draw_center_content(center_area, &mut frame);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_history](draw_history.md)
- [draw_input](draw_input.md)
- [LineKind](LineKind.md)
- [draw](draw.md)
- [draw_main_content](draw_main_content.md)
- [draw_right_content](draw_right_content.md)
- [draw_overlays](draw_overlays.md)
- [draw_tool_prompt](draw_tool_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
