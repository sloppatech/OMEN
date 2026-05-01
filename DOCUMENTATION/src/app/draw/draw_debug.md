## draw_debug

**Syntax:**
```rs
fn draw_debug(&mut self, area: Rect, frame: &mut Frame)
```

**Description:**
Renders the debug UI panel within the specified rectangular area by delegating to the core rendering utility. It visualizes scroll state, focus information, log levels, and active theme data for debugging purposes.

**Parameters:**
- `area` — The `Rect` defining the screen coordinates where the debug panel should be drawn.
- `frame` — A mutable reference to the current frame used for issuing drawing commands.

**Example:**
```rs
// Called internally during the render loop to display diagnostic overlays
self.draw_debug(debug_rect, &mut frame);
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
