## draw_debug

**Syntax:**
```rs
pub fn draw_debug(
    frame: &mut Frame,
    area: Rect,
    debug_output: &str,
    debug_scroll: u16,
    debug_autoscroll: bool,
    focus: &str,
    log_level: &str,
    theme: &crate::ui::theme::Theme,
);
```

**Description:**
Renders a bordered debug panel displaying filtered and paginated log output based on the current log level. It handles autoscrolling logic when enabled and dynamically adjusts the border style based on widget focus.

**Parameters:**
- `frame` — The drawing context used to render widgets onto the terminal UI.
- `area` — The rectangular region where the debug panel will be drawn.
- `debug_output` — The raw string containing all accumulated log messages.
- `debug_scroll` — The current vertical scroll offset in lines for manual navigation.
- `debug_autoscroll` — Boolean flag; if true, forces the view to jump to the latest entry.
- `focus` — A string identifier used to determine active/inactive border styling (e.g., "Debug").
- `log_level` — The current logging threshold (`error`, `warn`, `info`, or `debug`) used to filter visible lines.
- `theme` — The application theme providing styles for borders and text colors.

**Returns:**
None (void function).

**Example:**
```rs
// Minimal usage within a TUI render loop
fn render_ui(frame: &mut Frame, app: &App) {
    let debug_area = Layout::default().split(Splitter::vertical([Constraint::Length(20)]))[1];
    
    draw_debug(
        frame,
        debug_area,
        &app.debug_buffer,
        app.scroll_offset,
        true, // autoscroll enabled
        "Debug",
        "info",
        &app.theme,
    );
}
```
