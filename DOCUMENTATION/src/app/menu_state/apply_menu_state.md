## apply_menu_state

**Syntax:**
```rs
pub(crate) fn apply_menu_state(
    menu_bar: &mut MenuBar,
    model_state: &UIModelState,
    config: &Config,
    unsafe_selfmod_enabled: bool,
    theme_manager: &ThemeManager,
) -> ()
```

**Description:**
Synchronizes the application `MenuBar` with the current UI state, configuration settings, and active theme. It updates available models, reasoning modes, security statuses, and visual themes based on the provided inputs.

**Parameters:**
- `menu_bar` — A mutable reference to the `MenuBar` instance to be updated.
- `model_state` — The current `UIModelState` containing loaded and available model information.
- `config` — The application configuration used for reasoning mode, security settings, and theme data.
- `unsafe_selfmod_enabled` — A boolean flag indicating if unsafe self-modification is currently enabled.
- `theme_manager` — A reference to the `ThemeManager` required to apply visual themes.

**Returns:**
None (void function).

**Example:**
```rs
// Update menu bar with current state and configuration
apply_menu_state(
    &mut app.menu_bar,
    &state.model_state,
    &app.config,
    unsafe_selfmod_enabled,
    &app.theme_manager,
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [apply_theme_menu](apply_theme_menu.md)
- [update_menu_state](update_menu_state.md)
- [refresh_themes](refresh_themes.md)
<!-- OMEN:SEE_ALSO:END -->
