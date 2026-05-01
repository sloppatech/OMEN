## draw_sessions

**Syntax:**
```rs
fn draw_sessions(&self, area: Rect, frame: &mut Frame)
```

**Description:**
Renders the list of available sessions within a specified rectangular area using the current UI state and active theme. This method delegates the actual rendering logic to the `draw_sessions` function in the `crate::ui::render` module.

**Parameters:**
- `area` — The rectangular region (`Rect`) where the session list should be drawn.
- `frame` — A mutable reference to the terminal frame used for rendering operations.

**Example:**
```rs
// Called internally by the layout engine when refreshing the UI
self.draw_sessions(ui_rect, &mut frame);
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
