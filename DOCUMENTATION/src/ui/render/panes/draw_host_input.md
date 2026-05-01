## draw_host_input

**Syntax:**
```rs
pub fn draw_host_input(
    frame: &mut Frame,
    area: Rect,
    host_input_buffer: &str,
    theme: &crate::ui::theme::Theme,
)
```

**Description:**
Renders a bordered input widget titled "Configure Host (HOST:PORT)" within the specified UI area. It clears the target region and displays the `host_input_buffer` text with an active cursor positioned at the end of the content.

**Parameters:**
- `frame` — The rendering context used to draw widgets and set cursors.
- `area` — The parent layout rectangle defining the boundaries for the input widget calculation.
- `host_input_buffer` — The string content displayed inside the input box.
- `theme` — The theme object providing style configurations for labels, borders, and background colors.

**Returns:**
None (void function).

**Example:**
```rs
// Inside a render loop:
draw_host_input(
    frame, 
    screen_area, 
    "192.168.1.1:8080", 
    &app_state.theme()
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_terminal](draw_terminal.md)
- [draw_tool_pane](draw_tool_pane.md)
- [draw_input](draw_input.md)
- [ArtifactDrawState](ArtifactDrawState.md)
- [draw_artifact](draw_artifact.md)
<!-- OMEN:SEE_ALSO:END -->
