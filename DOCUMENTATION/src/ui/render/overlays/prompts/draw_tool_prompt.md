## draw_tool_prompt

**Syntax:**
```rs
pub fn draw_tool_prompt(
    frame: &mut Frame,
    area: Rect,
    call: &ToolCall,
    selected_index: usize,
    theme: &crate::ui::theme::Theme,
);
```

**Description:**
Renders a confirmation overlay dialog for tool execution requests within the specified screen area. It displays the tool details and renders three interactive buttons ("Allow Once", "Allow Session", "Deny") with visual highlighting based on the current selection index.

**Parameters:**
- `frame` — The rendering context used to draw widgets to the screen buffer.
- `area` — The rectangular region where the overlay dialog should be positioned and sized.
- `call` — Reference to the `ToolCall` struct containing the tool name and arguments to display.
- `selected_index` — Index of the currently selected button for visual highlighting (0, 1, or 2).
- `theme` — Reference to the active `Theme` providing colors and styles for UI elements.

**Example:**
```rs
// Minimal usage example within an update loop
draw_tool_prompt(
    &mut frame,
    Rect::new(5, 5, 20, 15), // Example area
    &current_call,
    selected_index,
    &theme_manager.get_theme(),
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_unload_prompt](draw_unload_prompt.md)
- [draw_startup_prompt](draw_startup_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
