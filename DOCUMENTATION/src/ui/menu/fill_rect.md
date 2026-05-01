## fill_rect

**Syntax:**
```rs
fn fill_rect(buf: &mut TuiBuf, rect: Rect, style: ratatui::style::Style)
```

**Description:**
Fills the specified rectangular area in a `TuiBuf` with spaces. If the rectangle has zero width or height, the function returns immediately without modifying the buffer.

**Parameters:**
- `buf` — The mutable terminal buffer to be modified.
- `rect` — The coordinates and dimensions of the area to fill.
- `style` — The styling attributes (e.g., color) applied to the filled characters.

**Example:**
```rs
// Fill a 10x5 area at (2,3) with blue text on black background
fill_rect(&mut buf, Rect::new(2, 3, 10, 5), Style::default().fg(Color::Blue));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MenuAction](MenuAction.md)
- [MenuItem](MenuItem.md)
- [Menu](Menu.md)
- [MenuBar](MenuBar.md)
- [default_menus](default_menus.md)
- [set_models](set_models.md)
- [set_themes](set_themes.md)
- [draw_bar](draw_bar.md)
<!-- OMEN:SEE_ALSO:END -->
