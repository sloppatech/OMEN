## draw_security_settings

**Syntax:**
```rs
fn draw_security_settings(&self, area: Rect, frame: &mut Frame)
```

**Description:**
Renders the security settings panel within the specified drawing area using the current configuration, UI state, and active theme. It delegates the actual rendering logic to the `ui::render` module while passing necessary context like cursor position and edit buffers.

**Parameters:**
- `area` — The rectangular region on the screen where the security settings should be drawn.
- `frame` — A mutable reference to the TUI frame used for all drawing operations.

**Example:**
```rs
// Called internally by the main loop to render the settings view
self.draw_security_settings(viewport, &mut frame);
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
