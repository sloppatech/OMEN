## config_is_multiline

**Syntax:**
```rs
pub fn config_is_multiline(field: ConfigFieldId) -> bool;
```

**Description:**
Determines whether the specified configuration field should be rendered as a multiline editor. It returns `true` if the field is `SecurityAllowedCommands`, and `false` for all other fields.

**Parameters:**
- `field` — The ID of the configuration field to check (`ConfigFieldId`).

**Returns:**
`true` if the field requires multiline input; otherwise, `false`.

**Example:**
```rs
if config_is_multiline(ConfigFieldId::SecurityAllowedCommands) {
    render_multiline_editor();
} else {
    render_single_line_editor();
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_config_buttons](draw_config_buttons.md)
- [ConfigEditorDrawState](ConfigEditorDrawState.md)
- [draw_config_editor](draw_config_editor.md)
- [config_field_help](config_field_help.md)
- [ConfigDetailDrawState](ConfigDetailDrawState.md)
- [draw_config_detail](draw_config_detail.md)
- [ConfigListDrawState](ConfigListDrawState.md)
- [draw_config_list](draw_config_list.md)
<!-- OMEN:SEE_ALSO:END -->
