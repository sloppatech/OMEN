## ConfigEditorState

**Syntax:**
```rs
pub struct ConfigEditorState {
    pub cursor: usize,
    pub scroll: u16,
    pub editing: bool,
    pub edit_buffer: String,
    pub edit_cursor: usize,
    pub edit_scroll: u16,
    pub edit_field: Option<ConfigFieldId>,
    pub picker: Option<ConfigPicker>,
    pub focus: ConfigFocus,
    pub button_cursor: usize,
    pub baseline_storage: StorageConfig,
    pub original: Option<Config>,
    pub restart_required: bool,
    pub editor_width: usize,
    pub editor_height: u16,
    pub list_page: usize,
}
```

**Description:**
Represents the complete runtime state of the configuration editor UI, tracking cursor positions, scroll offsets, and the current editing context. It encapsulates data required to render lists, text fields, and modals while managing changes before they are applied.

**Parameters:**
- `cursor` — Index of the currently selected item in the main list.
- `scroll` — Vertical scroll offset for the main configuration list.
- `editing` — Flag indicating if a value is currently being edited.
- `edit_buffer` — Temporary string buffer holding the user's input during editing.
- `edit_cursor` — Character index of the cursor within the edit buffer.
- `edit_scroll` — Vertical scroll offset for the text editor area.
- `edit_field` — The specific configuration field currently being edited (if any).
- `picker` — Reference to an active picker dialog (e.g., for selection menus).
- `focus` — Current input focus state of the UI component.
- `button_cursor` — Index of the highlighted button in action bars or modals.
- `baseline_storage` — Snapshot of the original configuration storage used for reset operations.
- `original` — A deep copy of the initial configuration to support "Cancel" functionality.
- `restart_required` — Boolean flag set when a setting change requires an application restart.
- `editor_width` / `editor_height` — Dimensions of the editor window or dialog area.
- `list_page` — Current page index for paginated list views.

**Returns:**
None (Structure declaration).

**Example:**
```rs
// Initializing a new state with default values
let mut state = ConfigEditorState {
    cursor: 0,
    scroll: 0,
    editing: false,
    edit_buffer: String::new(),
    // ... other fields initialized to defaults or loaded from config
};

// Accessing the restart requirement flag
if state.restart_required {
    println!("Restart required after applying changes.");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ConfigFocus](ConfigFocus.md)
- [ConfigFieldId](ConfigFieldId.md)
- [ConfigPicker](ConfigPicker.md)
- [ConfigItemKind](ConfigItemKind.md)
- [ConfigItem](ConfigItem.md)
- [default](default.md)
- [new](new.md)
- [reset](reset.md)
<!-- OMEN:SEE_ALSO:END -->
