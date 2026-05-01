## list_theme_names

**Syntax:**
```rs
pub(crate) fn list_theme_names(&self) -> Vec<String>
```

**Description:**
Scans the configured themes directory and returns a sorted, unique list of available theme names. It filters for files with the `.toml` extension, using their filename stems as the identifier.

**Parameters:**
- None (instance method on `ConfigUi`).

**Returns:**
A vector of strings containing the names of all detected themes, sorted alphabetically and deduplicated.

**Example:**
```rs
// Retrieve available theme names from the UI configuration
let available_themes = config_ui.list_theme_names();
println!("Loaded {} themes: {:?}", available_themes.len(), available_themes);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [open_config_view](open_config_view.md)
- [close_config_view](close_config_view.md)
- [toggle_bool_field](toggle_bool_field.md)
<!-- OMEN:SEE_ALSO:END -->
