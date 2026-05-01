## draw_overlays

**Syntax:**
```rs
fn draw_overlays(&self, area: Rect, frame: &mut Frame)
```

**Description:**
Draws various UI overlays and prompts (such as tool calls, security settings, sessions, and editors) within the specified rectangular area based on the current application state. This method conditionally renders components only when their corresponding flags in `pane_layout`, `tool_state`, or `model_state` are active.

**Parameters:**
- `area` — The `Rect` defining the boundaries where overlays should be drawn.
- `frame` — A mutable reference to the `Frame` used for rendering the UI elements.

**Example:**
```rs
// Minimal usage within a render loop
fn render(&mut self, area: Rect, frame: &mut Frame) {
    // ... draw main content ...
    
    self.draw_overlays(area, frame);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_tool_prompt](draw_tool_prompt.md)
- [draw_unload_prompt](draw_unload_prompt.md)
- [draw_host_input](draw_host_input.md)
- [draw_help](draw_help.md)
- [draw_security_settings](draw_security_settings.md)
- [draw_sessions](draw_sessions.md)
- [draw_mcp_servers](draw_mcp_servers.md)
- [draw_plan_overlay](draw_plan_overlay.md)
<!-- OMEN:SEE_ALSO:END -->
