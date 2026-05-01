## MenuItem

**Syntax:**
```rs
pub struct MenuItem {
    pub label: String,
    pub shortcut: Option<String>,
    pub action: Option<MenuAction>,
}
```

**Description:**
Represents a single item within a menu, defining its display text, optional keyboard shortcut, and the associated action to execute. This structure is used to construct menu configurations in the UI module.

**Parameters:**
- `label` — The visible text displayed for the menu item.
- `shortcut` — An optional string representing the keyboard shortcut key combination (e.g., "Ctrl+S").
- `action` — An optional `MenuAction` enum or value defining the logic triggered when the user selects this item.

**Example:**
```rs
// Creating a simple save menu item with a shortcut
let save_item = MenuItem {
    label: String::from("Save"),
    shortcut: Some(String::from("Ctrl+S")),
    action: Some(MenuAction::Save),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MenuAction](MenuAction.md)
- [fill_rect](fill_rect.md)
- [Menu](Menu.md)
- [MenuBar](MenuBar.md)
- [default_menus](default_menus.md)
- [set_models](set_models.md)
- [set_themes](set_themes.md)
- [draw_bar](draw_bar.md)
<!-- OMEN:SEE_ALSO:END -->
