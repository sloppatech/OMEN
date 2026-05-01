## config_is_multiline

**Syntax:**
```rs
pub(crate) fn config_is_multiline(field: ConfigFieldId) -> bool;
```

**Description:**  
Determines whether the specified configuration field requires multiline input handling. Returns true only if the field is `ConfigFieldId::SecurityAllowedCommands`.

**Parameters:**  
- `field` — The configuration field identifier to evaluate for multiline support.

**Returns:**  
`true` if the provided field ID corresponds to `SecurityAllowedCommands`, indicating special multiline processing; otherwise, `false`.

**Example:**
```rs
if config_is_multiline(ConfigFieldId::SecurityAllowedCommands) {
    // Configure input handling for security commands
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [open_config_view](open_config_view.md)
- [close_config_view](close_config_view.md)
- [toggle_bool_field](toggle_bool_field.md)
<!-- OMEN:SEE_ALSO:END -->
