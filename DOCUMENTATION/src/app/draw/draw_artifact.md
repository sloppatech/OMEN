## draw_artifact

**Syntax:**
```rs
fn draw_artifact(&mut self, area: Rect, frame: &mut Frame)
```

**Description:**
Renders the currently active artifact within a specified screen area by preparing and passing the necessary state to the rendering engine. It determines focus status and retrieves document progress or summary data from the current UI state.

**Parameters:**
- `area` — The rectangular region (`Rect`) where the artifact should be drawn on the screen.
- `frame` — A mutable reference to the frame buffer (`Frame`) used for rendering output.

**Example:**
```rs
// Minimal usage within a component's render loop
self.draw_artifact(screen_area, &mut self.frame);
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
