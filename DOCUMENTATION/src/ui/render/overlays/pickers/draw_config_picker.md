## draw_config_picker

**Syntax:**
```rs
pub fn draw_config_picker(
    frame: &mut Frame,
    area: Rect,
    title: &str,
    options: &[String],
    cursor: usize,
    scroll: u16,
    theme: &crate::ui::theme::Theme,
)
```

**Description:**
Renders a bordered configuration picker overlay within the specified frame area. It handles scrolling and highlights the selected item based on cursor position.

**Parameters:**
- `frame` — Mutable rendering context to draw the widget onto.
- `area` — Base rectangle used to calculate the popup's size and position.
- `title` — Text displayed in the border title bar (e.g., "Settings").
- `options` — Slice of strings representing the selectable list items.
- `cursor` — Index of the currently selected item for highlighting.
- `scroll` — Vertical offset to skip initial items when the list is long.
- `theme` — Theme reference providing colors and styles for UI elements.

**Example:**
```rs
draw_config_picker(
    &mut frame,
    Rect::new(0, 0, 10, 10),
    "Settings",
    &["Option A", "Option B"],
    0,
    0,
    &theme,
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_sessions](draw_sessions.md)
- [draw_mcp_servers](draw_mcp_servers.md)
<!-- OMEN:SEE_ALSO:END -->
