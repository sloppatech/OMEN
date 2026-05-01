## default_menus

**Syntax:**
```rs
pub fn default_menus() -> Self
```

**Description:**
Creates and returns a new instance of the menu manager initialized with a predefined set of standard UI menus (Agent, Model, Security, Settings, View, Docs, Help). It sets the initial state where no menu is open or active.

**Parameters:**
None

**Returns:**
A `Self` instance containing the default menu structure and initial state flags (`is_open: false`, `active_menu: None`).

**Example:**
```rs
let menus = MyMenuManager::default_menus();
// menus.menus now contains the standard "Agent", "Model", etc. menus.
assert!(!menus.is_open);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MenuAction](MenuAction.md)
- [MenuItem](MenuItem.md)
- [Menu](Menu.md)
- [fill_rect](fill_rect.md)
- [MenuBar](MenuBar.md)
- [set_models](set_models.md)
- [set_themes](set_themes.md)
- [draw_bar](draw_bar.md)
<!-- OMEN:SEE_ALSO:END -->
