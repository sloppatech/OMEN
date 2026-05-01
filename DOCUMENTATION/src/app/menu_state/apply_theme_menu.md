## apply_theme_menu

**Syntax:**
```rs
pub(super) fn apply_theme_menu(menu_bar: &mut MenuBar, config: &Config, theme_manager: &ThemeManager);
```

**Description:**
Scans the configured themes directory for `.toml` files to populate a list of available menu options. If no custom themes are found, it defaults to "CorporateAmber" and "IbmBlue", then updates the menu bar with this sorted list and the current active theme.

**Parameters:**
- `menu_bar` — The `MenuBar` instance to update with the new list of available themes.
- `config` — A reference to the application configuration, used to retrieve the currently selected UI theme.
- `theme_manager` — A reference to the `ThemeManager`, providing access to the directory containing theme files.

**Returns:**
This function is a procedure and returns no value; it modifies the state of the `menu_bar` directly.

**Example:**
```rs
// Initialize menu bar with available themes based on current config
apply_theme_menu(&mut self.menu_bar, &self.config, &self.theme_manager);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [update_menu_state](update_menu_state.md)
- [refresh_themes](refresh_themes.md)
- [apply_menu_state](apply_menu_state.md)
<!-- OMEN:SEE_ALSO:END -->
