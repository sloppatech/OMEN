## set_restrict_to_cwd_status

**Syntax:**
```rs
pub fn set_restrict_to_cwd_status(&mut self, restricted: bool)
```

**Description:**
Updates the label of the "Restrict to CWD" menu item within the "Security" menu to reflect its current status. The label displays an `[X]` if restricted or a `[ ]` otherwise.

**Parameters:**
- `restricted` — A boolean indicating whether the restriction to the Current Working Directory is currently active (`true`) or inactive (`false`).

**Example:**
```rs
// Enable the restriction, updating the menu item label to "Restrict to CWD [X]"
menu.set_restrict_to_cwd_status(true);

// Disable the restriction, updating the menu item label to "Restrict to CWD [ ]"
menu.set_restrict_to_cwd_status(false);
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
