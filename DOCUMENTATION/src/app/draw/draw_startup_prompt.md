## draw_startup_prompt

**Syntax:**
```rs
fn draw_startup_prompt(&self, model_id: &str, area: Rect, frame: &mut Frame)
```

**Description:**
Delegates the rendering of a startup prompt to the UI render module. It draws the confirmation dialog within the specified rectangular area on the given frame, passing along the current model ID and UI state.

**Parameters:**
- `model_id` — The identifier string for the currently loaded model.
- `area` — The `Rect` defining the drawing boundaries for the prompt.
- `frame` — A mutable reference to the terminal frame used for rendering operations.

**Example:**
```rs
// Minimal usage example within a component's draw method
self.draw_startup_prompt("model_v1", rect, &mut frame);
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
