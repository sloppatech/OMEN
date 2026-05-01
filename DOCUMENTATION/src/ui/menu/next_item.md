## next_item

**Syntax:**
```rs
pub fn next_item(&mut self)
```

**Description:**
Advances the active selection index to the next available menu item, skipping any entries that lack an associated action. The selection wraps around to the beginning of the list if the end is reached.

**Parameters:**
None

**Returns:**
This method returns nothing (void); it updates `self.active_item` internally.

**Example:**
```rs
// Advances selection in a circular menu, skipping disabled items
menu.next_item(); 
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
