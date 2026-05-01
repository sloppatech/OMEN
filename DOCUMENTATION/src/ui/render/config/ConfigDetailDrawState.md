## ConfigDetailDrawState

**Syntax:**
```rs
pub struct ConfigDetailDrawState<'a> {
    pub config_items: &'a [ConfigItem],
    pub cursor: usize,
    pub focus: &'a str,
    pub editing: bool,
}
```

**Description:**
Holds the runtime state and context required to render the detailed configuration editor view. It tracks the list of items being displayed, the current selection cursor, the active focus target, and whether an item is currently in edit mode.

**Parameters:**
- `config_items` — A slice of references to `ConfigItem` structs representing the available configuration entries to render.
- `cursor` — The zero-based index of the currently selected item within the list.
- `focus` — A string identifier indicating which specific part or field of the current item has focus (e.g., "name", "value").
- `editing` — A boolean flag indicating whether the user is actively editing the focused configuration value.

**Returns:**
N/A (This is a data structure, not a function).

**Example:**
```rs
// Usage in a render loop
let state = ConfigDetailDrawState {
    config_items: &app.config_list,
    cursor: 0,
    focus: "value",
    editing: false,
};

render_detail_view(&state);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_config_buttons](draw_config_buttons.md)
- [config_is_multiline](config_is_multiline.md)
- [ConfigEditorDrawState](ConfigEditorDrawState.md)
- [draw_config_editor](draw_config_editor.md)
- [config_field_help](config_field_help.md)
- [draw_config_detail](draw_config_detail.md)
- [ConfigListDrawState](ConfigListDrawState.md)
- [draw_config_list](draw_config_list.md)
<!-- OMEN:SEE_ALSO:END -->
