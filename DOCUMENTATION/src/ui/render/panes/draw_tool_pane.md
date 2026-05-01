## draw_tool_pane

**Syntax:**
```rs
pub fn draw_tool_pane(
    frame: &mut Frame,
    area: Rect,
    executing_tool_name: Option<&str>,
    executing_tool_elapsed_ms: Option<u64>,
    tool_call_log: &[UIToolCallEntry],
    theme: &crate::ui::theme::Theme,
) -> ()
```

**Description:**
Renders a bordered pane displaying the currently executing tool and a scrollable log of recent tool calls with status indicators. It utilizes the provided theme for styling borders, text, and status colors.

**Parameters:**
- `frame` — The rendering context used to draw widgets onto the terminal UI.
- `area` — The rectangular area where the tool pane will be rendered.
- `executing_tool_name` — Optional name of the tool currently running; displays a play icon if present.
- `executing_tool_elapsed_ms` — Optional elapsed time in milliseconds for the current execution, displayed alongside the name.
- `tool_call_log` — Slice of recent tool call entries to display as a history list (reversed order).
- `theme` — The theme object providing color schemes and styles for borders, text, and status indicators.

**Returns:**
This function does not return a value; it performs the rendering directly on the provided frame.

**Example:**
```rs
// Inside an app draw function:
draw_tool_pane(
    &mut f,
    Rect::new(10, 0, 20, 15),
    Some("search_files"),
    Some(450),
    &call_history,
    &app_theme,
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_terminal](draw_terminal.md)
- [draw_host_input](draw_host_input.md)
- [draw_input](draw_input.md)
- [ArtifactDrawState](ArtifactDrawState.md)
- [draw_artifact](draw_artifact.md)
<!-- OMEN:SEE_ALSO:END -->
