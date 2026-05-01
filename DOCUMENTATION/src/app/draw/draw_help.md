## draw_help

**Syntax:**
```rs
fn draw_help(&self, area: Rect, frame: &mut Frame)
```

**Description:**
Renders the application help content within the specified rectangular area using the current UI state and active theme. This method delegates the actual rendering logic to the `ui::render::draw_help` function.

**Parameters:**
- `area` — The `Rect` defining the screen region where the help text should be drawn.
- `frame` — A mutable reference to the TUI frame used for rendering operations.

**Example:**
```rs
// Minimal usage example within a component's draw method
fn draw(&mut self, area: Rect, frame: &mut Frame) {
    // ... other drawing logic ...
    self.draw_help(area, frame);
}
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
