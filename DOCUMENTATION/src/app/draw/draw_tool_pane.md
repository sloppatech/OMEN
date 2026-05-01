## draw_tool_pane

**Syntax:**
```rs
fn draw_tool_pane(&mut self, area: Rect, frame: &mut Frame)
```

**Description:**
Renders the active tool pane UI within the specified rectangular area and updates the frame. It delegates the actual rendering logic to `crate::ui::render::draw_tool_pane` using current execution state and theme data, then marks the application as needing a redraw.

**Parameters:**
- `area` — The `Rect` defining the screen coordinates where the pane should be drawn.
- `frame` — A mutable reference to the `Frame`, used by the renderer to draw elements on the display.

**Returns:**
None (void function).

**Example:**
```rs
// Called internally during the main render loop
self.draw_tool_pane(target_area, &mut frame);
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
