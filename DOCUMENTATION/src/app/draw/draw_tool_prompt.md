## draw_tool_prompt

**Syntax:**
```rs
fn draw_tool_prompt(&self, call: &ToolCall, area: Rect, frame: &mut Frame);
```

**Description:**
Renders the tool-specific input prompt within a designated screen area using the current application state and theme. This method delegates the actual rendering logic to the `crate::ui::render` module.

**Parameters:**
- `call` — Reference to the `ToolCall` containing details about the active tool interaction.
- `area` — The rectangular region (`Rect`) where the prompt should be drawn on the screen.
- `frame` — Mutable reference to the TUI `Frame`, allowing for drawing operations within this method call.

**Example:**
```rs
// Minimal usage example
self.draw_tool_prompt(&current_call, target_area, &mut frame);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LineKind](LineKind.md)
- [draw](draw.md)
- [draw_main_content](draw_main_content.md)
- [draw_center_content](draw_center_content.md)
- [draw_right_content](draw_right_content.md)
- [draw_overlays](draw_overlays.md)
- [draw_unload_prompt](draw_unload_prompt.md)
- [draw_startup_prompt](draw_startup_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
