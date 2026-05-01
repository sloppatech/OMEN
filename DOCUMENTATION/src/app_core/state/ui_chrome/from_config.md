## from_config

**Syntax:**
```rs
pub fn from_config(config: &crate::config::Config) -> Self;
```

**Description:**
Constructs a new `UiChrome` instance by extracting visibility flags for various UI components (terminal, artifacts, tree, debug, host) from the provided configuration object.

**Parameters:**
- `config` — A reference to the application's `Config` containing UI settings.

**Returns:**
A fully initialized `Self` instance with fields populated from the config and remaining defaults applied.

**Example:**
```rs
// Initialize UI state based on user configuration
let ui_state = UiChrome::from_config(&app_config);
if ui_state.show_terminal {
    // Render terminal view
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default](default.md)
- [PaneId](PaneId.md)
- [UiChromeState](UiChromeState.md)
- [set_focus](set_focus.md)
- [set_pane_visible](set_pane_visible.md)
- [toggle_pane](toggle_pane.md)
<!-- OMEN:SEE_ALSO:END -->
