## draw_unload_prompt

**Syntax:**
```rs
pub fn draw_unload_prompt(
    frame: &mut Frame,
    area: Rect,
    current_model_id: &str,
    new_model_id: &str,
    selected_index: usize,
    theme: &crate::ui::theme::Theme,
)
```

**Description:**
Renders a centered confirmation dialog prompting the user to switch from one model to another. The function draws a bordered window containing current/new model details and two selectable action buttons ("Yes, Unload" or "No, Cancel").

**Parameters:**
- `frame` — A mutable reference to the TUI frame used for rendering widgets.
- `area` — The parent rectangle defining the bounds within which the prompt is centered.
- `current_model_id` — The identifier of the model currently loaded in memory.
- `new_model_id` — The identifier of the target model intended for loading.
- `selected_index` — The index (0 or 1) of the button currently focused by keyboard navigation.
- `theme` — A reference to the UI theme object providing colors and styles for the prompt elements.

**Returns:**
None (void function).

**Example:**
```rs
// Minimal usage example within a TUI draw loop
draw_unload_prompt(
    frame,
    terminal_area,
    &current_model_id,
    &new_model_id,
    selected_index,
    theme,
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_startup_prompt](draw_startup_prompt.md)
- [draw_tool_prompt](draw_tool_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
