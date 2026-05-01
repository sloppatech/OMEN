## set_unsafe_selfmod_status

**Syntax:**
```rs
pub fn set_unsafe_selfmod_status(&mut self, enabled: bool)
```

**Description:**
Updates the "Unsafe SelfMod" label within the "Security" menu to indicate its current session status using a checkbox symbol.

**Parameters:**
- `enabled` — A boolean value indicating whether unsafe self-modification is currently active (`true`) or inactive (`false`).

**Example:**
```rs
// Minimal usage example
ui.set_unsafe_selfmod_status(true); // Updates label to "Unsafe SelfMod (Session) [X]"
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
