## draw_main_content

**Syntax:**
```rs
fn draw_main_content(&mut self, area: Rect, frame: &mut Frame)
```

**Description:**
Renders the main application content layout by dividing the provided area into sub-regions based on current pane visibility settings. It coordinates drawing of the tree panel, tool pane, center content, and artifact panel within a single pass.

**Parameters:**
- `area` — The root rectangular region allocated for the main content view.
- `frame` — The mutable frame object used to draw UI elements into the buffer.

**Example:**
```rs
// Called during the application's render loop
self.draw_main_content(main_area, frame);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw](draw.md)
- [draw_center_content](draw_center_content.md)
- [draw_right_content](draw_right_content.md)
- [draw_tool_pane](draw_tool_pane.md)
- [LineKind](LineKind.md)
- [draw_overlays](draw_overlays.md)
- [draw_tool_prompt](draw_tool_prompt.md)
- [draw_unload_prompt](draw_unload_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
