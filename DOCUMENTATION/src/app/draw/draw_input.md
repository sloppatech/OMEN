## draw_input

**Syntax:**
```rs
fn draw_input(&self, area: Rect, frame: &mut Frame)
```

**Description:**
Renders the input field interface within the specified rectangular area by delegating to the UI render module. It utilizes the current input buffer, focus state, generation status, and active theme to determine visual output.

**Parameters:**
- `area` — The rectangular region (`Rect`) where the input component should be drawn.
- `frame` — A mutable reference to the terminal frame used for rendering operations.

**Example:**
```rs
// Minimal usage within a render loop
self.draw_input(screen_area, &mut frame);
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
