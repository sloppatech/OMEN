## draw_help

**Syntax:**
```rs
pub fn draw_help(frame: &mut Frame, area: Rect, help_scroll: u16, theme: &crate::ui::theme::Theme)
```

**Description:**  
Renders the OMEN keyboard shortcuts help popup within a centered rectangular area, applying the current theme styles and scroll offset.

**Parameters:**
- `frame` — The TUI frame used to render widgets to the terminal buffer.
- `area` — The screen bounds relative to which the help popup is positioned.
- `help_scroll` — Vertical scroll offset (in lines) for scrolling through long shortcut lists.
- `theme` — A reference to the active theme providing colors and styles.

**Returns:**  
None (void function).

**Example:**
```rs
draw_help(&mut frame, screen_area, 0, &app.theme);
```
