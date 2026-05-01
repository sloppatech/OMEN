## MenuBar

**Syntax:**
```rs
pub struct MenuBar {
    pub menus: Vec<Menu>,
    pub active_menu: Option<usize>,
    pub active_item: usize,
    pub is_open: bool,
}
```

**Description:**
Represents the container for a menu bar UI component. Tracks the collection of sub-menus and their current selection state.

**Example:**
```rs
let mut bar = MenuBar {
    menus: vec![Menu::new("File"), Menu::new("Edit")],
    active_menu: None,
    active_item: 0,
    is_open: false,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Menu](Menu.md)
- [fill_rect](fill_rect.md)
- [MenuAction](MenuAction.md)
- [MenuItem](MenuItem.md)
- [default_menus](default_menus.md)
- [set_models](set_models.md)
- [set_themes](set_themes.md)
- [draw_bar](draw_bar.md)
<!-- OMEN:SEE_ALSO:END -->
