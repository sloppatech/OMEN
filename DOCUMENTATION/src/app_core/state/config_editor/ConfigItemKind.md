## ConfigItemKind

**Syntax:**
```rs
pub enum ConfigItemKind {
    Field(ConfigFieldId),
    Header,
    SaveAll,
}
```

**Description:**
Represents different types of configuration items that can be managed in the config editor state. Each variant corresponds to a specific UI element or action within the configuration interface.

**Parameters:**
- `ConfigFieldId` — unique identifier for a configurable field (used with Field variant)

**Returns:**
N/A (enum definition, not a function)

**Example:**
```rs
// Match on config item types
match config_item {
    ConfigItemKind::Field(id) => edit_field(id),
    ConfigItemKind::Header => show_section_header(),
    ConfigItemKind::SaveAll => save_all_changes(),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ConfigFieldId](ConfigFieldId.md)
- [ConfigFocus](ConfigFocus.md)
- [ConfigItem](ConfigItem.md)
- [ConfigPicker](ConfigPicker.md)
- [ConfigEditorState](ConfigEditorState.md)
- [default](default.md)
- [new](new.md)
- [reset](reset.md)
<!-- OMEN:SEE_ALSO:END -->
