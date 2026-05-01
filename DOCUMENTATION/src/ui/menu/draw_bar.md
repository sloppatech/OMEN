## draw_bar

**Syntax:**
```rs
pub fn draw_bar(&self, area: Rect, buf: &mut TuiBuf, theme: &theme::Theme)
```

**Description:**
Renders the application's main menu bar within the specified rectangular area using the provided buffer and theme. It fills the background with the configured color and draws each menu item label, highlighting the active one if defined.

**Parameters:**
- `area` — The `Rect` defining the boundaries of the menu bar to be drawn.
- `buf` — A mutable reference to the `TuiBuf` where the rendering output is written.
- `theme` — The `Theme` object providing colors and styles for inactive and active menu labels, as well as the background color.

**Example:**
```rs
// Minimal usage example within a render loop
let rect = Rect::new(0, 0, width, 1);
menu.draw_bar(rect, &mut buffer, &theme);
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
