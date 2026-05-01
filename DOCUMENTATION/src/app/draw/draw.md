## draw

**Syntax:**
```rs
pub fn draw(&mut self, frame: &mut Frame)
```

**Description:**
Renders the complete application interface by clearing the background, drawing the menu bar, conditional content views (configuration or main), and terminal pane. It updates internal state flags and renders overlays if the menu is open.

**Parameters:**
- `frame` — A mutable reference to the `Frame` object used for rendering buffer access and area queries.

**Returns:**
None (void function).

**Example:**
```rs
// Called once per frame inside the main event loop
app.draw(&mut frame);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_main_content](draw_main_content.md)
- [draw_overlays](draw_overlays.md)
- [draw_terminal](draw_terminal.md)
- [draw_status](draw_status.md)
- [LineKind](LineKind.md)
- [draw_center_content](draw_center_content.md)
- [draw_right_content](draw_right_content.md)
- [draw_tool_prompt](draw_tool_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
