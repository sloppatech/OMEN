## draw_health_overlay

**Syntax:**
```rs
fn draw_health_overlay(&self, area: Rect, frame: &mut Frame)
```

**Description:**
Renders the health overlay UI element within the specified rectangular area using current theme and state settings. This function delegates the rendering logic to the internal `ui::render` module.

**Parameters:**
- `area` — The rectangular region where the health overlay should be drawn.
- `frame` — A mutable reference to the drawing frame used for rendering operations.

**Example:**
```rs
// Minimal usage example within a component method
my_component.draw_health_overlay(screen_area, &mut draw_frame);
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
