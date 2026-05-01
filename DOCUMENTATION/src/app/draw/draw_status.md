## draw_status

**Syntax:**
```rs
fn draw_status(&mut self, area: Rect, frame: &mut Frame);
```

**Description:**
Renders the status bar UI for the application within a specified area and frame. It aggregates current system metrics (connection state, model info, LLM phase), plan progress, and generation timing into a `StatusBarState` struct before delegating to the rendering engine. If the agent is currently generating text, it schedules an immediate redraw to update dynamic counters.

**Parameters:**
- `area` — The rectangular region (`Rect`) where the status bar should be drawn.
- `frame` — A mutable reference to the TUI frame used for drawing operations.

**Example:**
```rs
// Called internally during the main loop to render the bottom status line
let area = Rect::new(0, 19, width, 2); // Status bar position
app.draw_status(area, &mut frame);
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
