## default

**Syntax:**
```rs
impl Default for ConfigEditor {
    fn default() -> Self;
}
```

**Description:**
Creates a new `ConfigEditor` instance with all fields initialized to their default values, such as zeroed cursors and scroll positions.

**Returns:**
A fully constructed `ConfigEditor` struct ready for use.

**Example:**
```rs
let editor = ConfigEditor::default();
// Editor is now initialized with cursor=0, editing=false, etc.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ConfigFocus](ConfigFocus.md)
- [new](new.md)
- [ConfigFieldId](ConfigFieldId.md)
- [ConfigItemKind](ConfigItemKind.md)
- [ConfigItem](ConfigItem.md)
- [ConfigPicker](ConfigPicker.md)
- [ConfigEditorState](ConfigEditorState.md)
- [reset](reset.md)
<!-- OMEN:SEE_ALSO:END -->
