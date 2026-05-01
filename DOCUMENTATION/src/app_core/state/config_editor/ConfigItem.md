## ConfigItem

**Syntax:**
```rs
pub struct ConfigItem {
    pub key: String,
    pub value: String,
    pub kind: ConfigItemKind,
}
```

**Description:**
Represents a single configuration entry within the application state, storing its identifier, content, and type classification.

**Example:**
```rs
let config = ConfigItem {
    key: "theme".to_string(),
    value: "dark".to_string(),
    kind: ConfigItemKind::Color,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ConfigItemKind](ConfigItemKind.md)
- [ConfigFocus](ConfigFocus.md)
- [ConfigFieldId](ConfigFieldId.md)
- [ConfigPicker](ConfigPicker.md)
- [ConfigEditorState](ConfigEditorState.md)
- [default](default.md)
- [new](new.md)
- [reset](reset.md)
<!-- OMEN:SEE_ALSO:END -->
