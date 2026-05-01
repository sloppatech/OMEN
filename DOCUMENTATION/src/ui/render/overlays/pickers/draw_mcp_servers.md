## draw_mcp_servers

**Syntax:**
```rs
pub fn draw_mcp_servers(
    frame: &mut Frame,
    area: Rect,
    mcp_servers: &[UIMcpServer],
    cursor: usize,
    theme: &crate::ui::theme::Theme,
)
```

**Description:**
Renders an interactive popup overlay displaying a list of available MCP servers. Highlights the currently selected server based on the cursor index and displays keyboard navigation hints below the list.

**Parameters:**
- `frame` — Mutable reference to the UI rendering frame context used for drawing widgets.
- `area` — The rectangular area where the popup window is positioned relative to the screen.
- `mcp_servers` — Slice of `UIMcpServer` objects containing server data and status information.
- `cursor` — Index indicating which server in the list is currently selected.
- `theme` — Reference to the application theme providing colors for styles, backgrounds, and borders.

**Example:**
```rs
// Called within a parent render method
draw_mcp_servers(
    frame, 
    popup_rect, 
    &state.servers, 
    state.cursor_index, 
    &app.theme
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_sessions](draw_sessions.md)
- [draw_config_picker](draw_config_picker.md)
<!-- OMEN:SEE_ALSO:END -->
