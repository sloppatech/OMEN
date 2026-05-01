## draw_plan_overlay

**Syntax:**
```rs
fn draw_plan_overlay(&self, area: Rect, frame: &mut Frame);
```

**Description:**
Renders the current active plan as a checklist overlay within the specified rectangular area. If no plan is active, it displays a "No active plan." message instead of the checklist content.

**Parameters:**
- `area` — The `Rect` defining the screen or widget boundaries where the overlay will be drawn.
- `frame` — A mutable reference to the `Frame`, used by the rendering system to draw the visual elements.

**Example:**
```rs
// Minimal usage within a render loop
let area = Rect::new(10, 10, 20, 5);
self.draw_plan_overlay(area, frame);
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
