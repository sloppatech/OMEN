## draw_mcp_servers

**Syntax:**
```rs
fn draw_mcp_servers(&self, area: Rect, frame: &mut Frame)
```

**Description:**
Renders the list of configured MCP servers within a specified layout area. This method delegates the actual drawing logic to the UI rendering module while passing relevant state and theme data.

**Parameters:**
- `area` — The rectangular region where the server list should be drawn.
- `frame` — A mutable reference to the TUI frame used for rendering primitives.

**Example:**
```rs
// Called internally by the main draw loop when the MCP pane is active
self.draw_mcp_servers(pane_area, &mut self.frame);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LineKind](LineKind.md)
- [draw](draw.md)
- [draw_main_content](draw_main_content.md)
- [draw_center_content](draw_center_content.md)
- [draw_right_content](draw_right_content.md)
- [draw_overlays](draw_overlays.md)
- [draw_tool_prompt](draw_tool_prompt.md)
- [draw_unload_prompt](draw_unload_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
