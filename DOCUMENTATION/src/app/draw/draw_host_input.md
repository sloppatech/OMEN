## draw_host_input

**Syntax:**
```rs
fn draw_host_input(&self, area: Rect, frame: &mut Frame);
```

**Description:**
Renders the host input field within the specified screen area using the current UI state and active theme.

**Parameters:**
- `area` — The rectangular region on the display where the input should be drawn.
- `frame` — A mutable reference to the terminal frame used for rendering operations.

**Example:**
```rs
// Minimal usage example within a component's update loop
draw_host_input(Rect::default(), &mut Frame);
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
