## prev_item

**Syntax:**
```rs
pub fn prev_item(&mut self)
```

**Description:**
Moves the selection in the currently active menu to the previous item that has a defined action, wrapping around to the end if necessary. Skips any items where `action` is `None`.

**Parameters:**
- None

**Returns:**
This function returns no value; it updates the internal state of the object.

**Example:**
```rs
// Moves selection up in the active menu loop, skipping disabled entries
menu.prev_item(); 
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
