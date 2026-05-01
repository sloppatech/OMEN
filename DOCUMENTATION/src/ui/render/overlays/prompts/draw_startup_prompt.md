## draw_startup_prompt

**Syntax:**
```rs
pub fn draw_startup_prompt(
    frame: &mut Frame,
    area: Rect,
    model_id: &str,
    selected_index: usize,
    theme: &crate::ui::theme::Theme,
)
```

**Description:**
Renders a centered modal dialog prompting the user to load a specific model at startup. The function clears and styles the background within the allocated area before rendering the instruction text and "Load" / "Cancel" action buttons based on the provided theme.

**Parameters:**
- `frame` — The TUI frame used for rendering widgets.
- `area` — The bounding rectangle where the dialog should be positioned relative to the screen.
- `model_id` — The identifier of the model currently selected or suggested for loading.
- `selected_index` — The index (0 for "Load", 1 for "Cancel") indicating which button is currently highlighted.
- `theme` — The current theme object providing colors and styles for UI elements.

**Example:**
```rs
// Assuming 'frame', 'area', and 'theme' are initialized in a TUI loop
draw_startup_prompt(
    &mut frame,
    area,
    "model_v1",
    0, // Highlighting "Load"
    theme,
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_unload_prompt](draw_unload_prompt.md)
- [draw_tool_prompt](draw_tool_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
