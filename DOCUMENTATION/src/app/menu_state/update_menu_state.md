## update_menu_state

**Syntax:**
```rs
pub(super) fn update_menu_state(&mut self)
```

**Description:**
Updates the menu bar interface by synchronizing it with the current model state, application configuration, and UI flags. It leverages `apply_menu_state` to adjust menu visibility and enabled states dynamically based on the active theme manager.

**Parameters:**
- None (this method takes only `self`, accessing internal fields like `menu_bar`, `model_state`, `config`, `ui_state`, and `theme_manager`).

**Example:**
```rs
// Called during a view refresh or state change to update menu availability.
fn on_view_refresh(&mut self) {
    self.update_menu_state();
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [apply_menu_state](apply_menu_state.md)
- [refresh_themes](refresh_themes.md)
- [apply_theme_menu](apply_theme_menu.md)
<!-- OMEN:SEE_ALSO:END -->
