## set_themes

**Syntax:**
```rs
pub fn set_themes(&mut self, themes: &[String], current_theme: &str)
```

**Description:**
Updates the "View" menu to list available themes, inserting them after any existing separator. It formats the label of the currently active theme with a bullet point and links all items to a `SelectTheme` action.

**Parameters:**
- `themes` — A slice of strings containing the names of all available themes to display.
- `current_theme` — The name of the theme currently in use, which is marked distinctly in the menu list.

**Example:**
```rs
// Updates the View menu with "Dark" and "Light", marking "Dark" as current
menu.set_themes(&["Dark", "Light"], "Dark");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MenuAction](MenuAction.md)
- [MenuItem](MenuItem.md)
- [fill_rect](fill_rect.md)
- [Menu](Menu.md)
- [MenuBar](MenuBar.md)
- [default_menus](default_menus.md)
- [set_models](set_models.md)
- [draw_bar](draw_bar.md)
<!-- OMEN:SEE_ALSO:END -->
