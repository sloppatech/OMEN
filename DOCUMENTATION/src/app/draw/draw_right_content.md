## draw_right_content

**Syntax:**
```rs
fn draw_right_content(&mut self, area: Rect, frame: &mut Frame)
```

**Description:**
Renders the primary artifact and optional debug pane within a specified right-side layout area. It calculates the sub-areas for content and debug views before delegating the drawing tasks to respective renderers.

**Parameters:**
- `area` — The rectangular region allocated for the right-hand side content.
- `frame` — A mutable reference to the frame used for rendering operations.

**Example:**
```rs
// minimal usage example
let mut frame = Frame::new();
let area = Rect { x: 0, y: 0, width: 10, height: 10 };
pane.draw_right_content(area, &mut frame);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_debug](draw_debug.md)
- [draw_artifact](draw_artifact.md)
- [LineKind](LineKind.md)
- [draw](draw.md)
- [draw_main_content](draw_main_content.md)
- [draw_center_content](draw_center_content.md)
- [draw_overlays](draw_overlays.md)
- [draw_tool_prompt](draw_tool_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
