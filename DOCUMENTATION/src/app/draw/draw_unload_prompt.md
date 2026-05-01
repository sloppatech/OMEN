## draw_unload_prompt

**Syntax:**
```rs
fn draw_unload_prompt(&self, model_id: &str, area: Rect, frame: &mut Frame)
```

**Description:**
Renders the prompt for unloading a loaded AI model or displays the startup prompt if no model is currently active. It delegates rendering logic based on the current application state and theme configuration.

**Parameters:**
- `model_id` — The identifier of the model to be unloaded.
- `area` — The rectangular screen region where the prompt should be drawn.
- `frame` — A mutable reference to the TUI frame used for rendering primitives.

**Example:**
```rs
// Minimal usage example within an update loop
draw_unload_prompt(&self, "model_v1", screen_area, &mut frame);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_startup_prompt](draw_startup_prompt.md)
- [LineKind](LineKind.md)
- [draw](draw.md)
- [draw_main_content](draw_main_content.md)
- [draw_center_content](draw_center_content.md)
- [draw_right_content](draw_right_content.md)
- [draw_overlays](draw_overlays.md)
- [draw_tool_prompt](draw_tool_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
