## next_menu

**Syntax:**
```rs
pub fn next_menu(&mut self)
```

**Description:**
Advances the active menu to the next one in the list and resets the currently selected item index. If no menu is currently active, this method performs no action.

**Parameters:**
None

**Example:**
```rs
// Advance to the next menu screen
menu.next_menu();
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
