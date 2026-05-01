## prev_menu

**Syntax:**
```rs
pub fn prev_menu(&mut self)
```

**Description:**
Navigates to the previous menu in the stack by decrementing the `active_menu` index. If the current index is 0, it loops around to the last available menu and resets the active item selection to the first item (index 0).

**Parameters:**
- None

**Returns:**
None (Void function)

**Example:**
```rs
// Navigate back to the previous menu in a TApplication instance
app.prev_menu();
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
