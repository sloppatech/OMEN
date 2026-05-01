## ConfigEditorDrawState

**Syntax:**
```rs
pub struct ConfigEditorDrawState<'a> {
    pub edit_field: Option<&'a crate::app_core::state::config_editor::ConfigFieldId>,
    pub edit_buffer: &'a str,
    pub edit_cursor: usize,
    pub edit_scroll: u16,
}
```

**Description:**
Holds the runtime state required to render and manage a configuration editor field during a draw cycle. It tracks the specific configuration field being edited, the current text buffer, cursor position, and scroll offset.

**Parameters:**
- `edit_field` — The ID of the configuration field currently associated with this editor instance, or `None` if no field is active.
- `edit_buffer` — The mutable string content displayed in the edit area.
- `edit_cursor` — The zero-based index indicating the current cursor position within the buffer.
- `edit_scroll` — The vertical scroll offset used to align the visible portion of the text with the viewport.

**Example:**
```rs
// Initialize a draw state for an active config field
let draw_state = ConfigEditorDrawState {
    edit_field: Some(config_id),
    edit_buffer: "value",
    edit_cursor: 5,
    edit_scroll: 0,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_config_buttons](draw_config_buttons.md)
- [config_is_multiline](config_is_multiline.md)
- [draw_config_editor](draw_config_editor.md)
- [config_field_help](config_field_help.md)
- [ConfigDetailDrawState](ConfigDetailDrawState.md)
- [draw_config_detail](draw_config_detail.md)
- [ConfigListDrawState](ConfigListDrawState.md)
- [draw_config_list](draw_config_list.md)
<!-- OMEN:SEE_ALSO:END -->
