## draw_terminal

**Syntax:**
```rs
pub fn draw_terminal(frame: &mut Frame, area: Rect, focus: &str, theme: &crate::ui::theme::Theme)
```

**Description:**
Renders the terminal pane within a specified rectangular area, applying active or inactive border styles based on the current focus state.

**Parameters:**
- `frame` — The rendering frame to draw widgets onto.
- `area` — The rectangular region where the widget will be rendered.
- `focus` — A string identifier used to determine if the terminal is currently focused (e.g., "Terminal").
- `theme` — The theme object providing styles for borders and text.

**Example:**
```rs
draw_terminal(&mut frame, rect_area, "Terminal", &app.theme);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_host_input](draw_host_input.md)
- [draw_tool_pane](draw_tool_pane.md)
- [draw_input](draw_input.md)
- [ArtifactDrawState](ArtifactDrawState.md)
- [draw_artifact](draw_artifact.md)
<!-- OMEN:SEE_ALSO:END -->
