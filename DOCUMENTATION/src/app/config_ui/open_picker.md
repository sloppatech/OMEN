## open_picker

**Syntax:**
```rs
pub(crate) fn open_picker(&mut self, field: ConfigFieldId)
```

**Description:**
Opens a selection picker dialog for the specified configuration field by populating it with available options and setting the current value as the initial cursor position. If no options are available for the given field, a warning message is logged and the function exits early.

**Parameters:**
- `field` — The identifier of the configuration field to open (e.g., UI Theme, LLM Model, or Log Level).

**Example:**
```rs
// Opens the "Select Theme" picker for the current configuration state
config.open_picker(ConfigFieldId::UiTheme);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [list_theme_names](list_theme_names.md)
- [open_config_view](open_config_view.md)
- [close_config_view](close_config_view.md)
<!-- OMEN:SEE_ALSO:END -->
