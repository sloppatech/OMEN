## draw_tool_browse_tab

**Syntax:**
```rs
fn draw_tool_browse_tab(
    frame: &mut Frame,
    inner: Rect,
    pane: &ToolPaneState,
    focused: bool,
    theme: &crate::ui::theme::Theme,
)
```

**Description:**
Renders the list of available tools within a specific rectangular region, handling empty states and scrollable pagination. It highlights the currently selected tool if the pane has focus.

**Parameters:**
- `frame` — The rendering frame used to draw widgets.
- `inner` — The rectangle defining the bounds of the tab area.
- `pane` — The state object containing the list of tools and the current selection cursor index.
- `focused` — A boolean indicating whether this pane currently has keyboard focus for highlighting purposes.
- `theme` — The theme object providing styles for text, selected items, and wrapping behavior.

**Returns:**
None (void function).

**Example:**
```rs
// Minimal usage within a render loop
draw_tool_browse_tab(frame, bounds, &pane_state, is_focused, &app_theme);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_terminal](draw_terminal.md)
- [draw_host_input](draw_host_input.md)
- [draw_tool_pane](draw_tool_pane.md)
- [draw_tool_log_tab](draw_tool_log_tab.md)
- [draw_input](draw_input.md)
- [ArtifactDrawState](ArtifactDrawState.md)
- [draw_artifact](draw_artifact.md)
<!-- OMEN:SEE_ALSO:END -->
