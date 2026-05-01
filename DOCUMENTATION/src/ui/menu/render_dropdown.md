## render_dropdown

**Syntax:**
```rs
pub fn render_dropdown(&self, area: Rect, buf: &mut TuiBuf, theme: &theme::Theme)
```

**Description:**
Renders the dropdown menu list beneath a specific top-level menu item if the menu is active and not empty. It calculates position based on the current cursor offset, draws the container block with borders, and iterates through items to display labels and shortcuts with appropriate selection highlighting.

**Parameters:**
- `area` — The bounding rectangle of the parent menu bar used for calculating dropdown positioning.
- `buf` — A mutable reference to the terminal buffer (`TuiBuf`) where glyphs are drawn.
- `theme` — The active theme object providing styles and colors for backgrounds, borders, and text.

**Example:**
```rs
// Usage within a TUI render loop context
let mut buf = Terminal::buffer();
menu.render_dropdown(menu_bar_area, &mut buf, &app.theme);
terminal.draw(|t| t.present(&buf));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [fill_rect](fill_rect.md)
- [MenuAction](MenuAction.md)
- [MenuItem](MenuItem.md)
- [Menu](Menu.md)
- [MenuBar](MenuBar.md)
- [default_menus](default_menus.md)
- [set_models](set_models.md)
- [set_themes](set_themes.md)
<!-- OMEN:SEE_ALSO:END -->
