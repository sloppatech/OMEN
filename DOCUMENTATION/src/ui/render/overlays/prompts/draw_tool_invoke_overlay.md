## draw_tool_invoke_overlay

**Syntax:**
```rs
pub fn draw_tool_invoke_overlay(
    frame: &mut Frame,
    area: Rect,
    state: &ToolInvokeState,
    theme: &crate::ui::theme::Theme,
)
```

**Description:**
Renders a centered overlay window that allows users to input parameters and execute a specific tool. It dynamically adjusts the layout based on available space, displaying descriptions, parameter fields with active cursor handling, error messages, and action buttons.

**Parameters:**
- `frame` — The terminal UI rendering frame used to draw widgets and update the buffer.
- `area` — The rectangular boundary within which the overlay should be centered.
- `state` — The current application state containing tool definitions, parameter values, active field indices, and error messages.
- `theme` — The theme object providing color styles for borders, backgrounds, text, and active states.

**Returns:**
None (void procedure).

**Example:**
```rs
// Minimal usage within a render loop
frame.render_widget(
    draw_tool_invoke_overlay(frame, terminal_area, &tool_state, &theme),
    terminal_area, // This line is invalid as the function returns void; 
                   // The call should be inside the closure passed to frame.render_with or similar.
);

// Correct usage pattern:
draw_tool_invoke_overlay(&mut frame, area, &current_tool_state, &app_theme);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_unload_prompt](draw_unload_prompt.md)
- [draw_startup_prompt](draw_startup_prompt.md)
- [draw_tool_prompt](draw_tool_prompt.md)
- [draw_tool_inspect_overlay](draw_tool_inspect_overlay.md)
<!-- OMEN:SEE_ALSO:END -->
