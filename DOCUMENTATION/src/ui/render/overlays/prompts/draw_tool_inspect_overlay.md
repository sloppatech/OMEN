## draw_tool_inspect_overlay

**Syntax:**
```rs
pub fn draw_tool_inspect_overlay(
    frame: &mut Frame,
    area: Rect,
    state: &ToolInspectState,
    theme: &crate::ui::theme::Theme,
)
```

**Description:**
Renders a centered, bordered overlay window displaying the current tool's inspection details, including its name, status, and arguments. The function calculates appropriate dimensions based on the provided area and applies the current UI theme to style the background, borders, and text.

**Parameters:**
- `frame` — A mutable reference to the TUI frame for rendering operations.
- `area` — The bounding rectangle within which the overlay should be centered and constrained.
- `state` — Reference to the `ToolInspectState` containing the tool's name, status, arguments, and optional elapsed time.
- `theme` — Reference to the active `Theme` used for determining colors and styles (borders, backgrounds, text).

**Returns:**
None. This is a void procedure that modifies the frame buffer directly.

**Example:**
```rs
// Minimal usage within a render loop
draw_tool_inspect_overlay(
    &mut frame,
    terminal_area,
    &tool_state,
    &app.theme,
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_unload_prompt](draw_unload_prompt.md)
- [draw_startup_prompt](draw_startup_prompt.md)
- [draw_tool_prompt](draw_tool_prompt.md)
- [draw_tool_invoke_overlay](draw_tool_invoke_overlay.md)
<!-- OMEN:SEE_ALSO:END -->
