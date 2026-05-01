## ConfigPicker

**Syntax:**
```rs
pub struct ConfigPicker {
    pub title: String,
    pub field: ConfigFieldId,
    pub options: Vec<String>,
    pub cursor: usize,
    pub scroll: u16,
}
```

**Description:**
Represents the state of a configuration picker UI component used for selecting values from a list. It tracks the current selection position and scroll offset to manage navigation within potentially long option lists.

**Parameters:**
- `title` — The display label shown at the top of the picker window.
- `field` — The unique identifier of the configuration setting being edited.
- `options` — The vector of available string values for the user to choose from.
- `cursor` — The index of the currently highlighted option in the list.
- `scroll` — The number of lines scrolled within the options view, allowing navigation beyond visible bounds.

**Example:**
```rs
// Initialize a ConfigPicker with three options
let picker = ConfigPicker {
    title: "Select Mode".to_string(),
    field: ConfigFieldId::Mode,
    options: vec!["Fast".to_string(), "Balanced".to_string(), "Slow".to_string()],
    cursor: 0,
    scroll: 0,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ConfigFieldId](ConfigFieldId.md)
- [ConfigFocus](ConfigFocus.md)
- [ConfigItemKind](ConfigItemKind.md)
- [ConfigItem](ConfigItem.md)
- [ConfigEditorState](ConfigEditorState.md)
- [default](default.md)
- [new](new.md)
- [reset](reset.md)
<!-- OMEN:SEE_ALSO:END -->
