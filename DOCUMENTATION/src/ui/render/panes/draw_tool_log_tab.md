## draw_tool_log_tab

**Syntax:**
```rs
fn draw_tool_log_tab(
    frame: &mut Frame,
    inner: Rect,
    executing_tool_name: Option<&str>,
    executing_tool_elapsed_ms: Option<u66>,
    tool_call_log: &[UIToolCallEntry],
    pane: &ToolPaneState,
    focused: bool,
    theme: &crate::ui::theme::Theme,
)
```

**Description:**
Renders the tool log pane by displaying a live execution status header and a scrollable list of completed or failed calls. It supports highlighting the selected entry in the list and displays associated arguments at the bottom when focus is active.

**Parameters:**
- `frame` — The rendering context used to draw widgets into the terminal UI.
- `inner` — The rectangular area allocated for this pane's content.
- `executing_tool_name` — Optional name of a tool currently running; if present, displayed at the top with an elapsed timer.
- `executing_tool_elapsed_ms` — Optional duration in milliseconds corresponding to the executing tool.
- `tool_call_log` — Slice of log entries (`UIToolCallEntry`) representing past interactions, rendered newest first.
- `pane` — State object containing the current selection cursor index (`log_cursor`).
- `focused` — Boolean indicating if this pane currently has input focus for highlighting purposes.
- `theme` — Theme configuration providing colors and styles for text and interactive elements.

**Example:**
```rs
// Minimal usage within a render loop
draw_tool_log_tab(
    &mut frame,
    rect,
    Some("search"),
    Some(1250),
    log_entries,
    &state,
    true,
    theme,
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_terminal](draw_terminal.md)
- [draw_host_input](draw_host_input.md)
- [draw_tool_pane](draw_tool_pane.md)
- [draw_tool_browse_tab](draw_tool_browse_tab.md)
- [draw_input](draw_input.md)
- [ArtifactDrawState](ArtifactDrawState.md)
- [draw_artifact](draw_artifact.md)
<!-- OMEN:SEE_ALSO:END -->
