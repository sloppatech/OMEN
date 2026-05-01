## ConfigFocus

**Syntax:**
```rs
pub enum ConfigFocus {
    List,
    Editor,
    Buttons,
}
```

**Description:**
Defines the active focus area within the configuration editor UI state machine. Used to route keyboard input and rendering logic to the appropriate component.

**Example:**
```rs
// Match on current focus to handle input
match config.focus {
    ConfigFocus::List => process_list_keys(),
    ConfigFocus::Editor => process_text_input(),
    _ => {}
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ConfigFieldId](ConfigFieldId.md)
- [ConfigItemKind](ConfigItemKind.md)
- [ConfigItem](ConfigItem.md)
- [ConfigPicker](ConfigPicker.md)
- [ConfigEditorState](ConfigEditorState.md)
- [default](default.md)
- [new](new.md)
- [reset](reset.md)
<!-- OMEN:SEE_ALSO:END -->
