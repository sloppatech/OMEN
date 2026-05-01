## ConfigListDrawState

**Syntax:**
```rs
pub struct ConfigListDrawState<'a> {
    pub config_items: &'a [crate::app_core::state::config_editor::ConfigItem],
    pub cursor: usize,
    pub scroll: u16,
    pub focus: &'a str,
}
```

**Description:**
Holds the runtime state required to render a configuration list in the user interface. It tracks the item collection, current selection index, scroll offset, and active focus mode.

**Parameters:**
- `config_items` — A slice of references to `ConfigItem` representing the available configuration entries.
- `cursor` — The zero-based index of the currently selected item in the list.
- `scroll` — The vertical scroll offset for the visible area of the list.
- `focus` — A string identifier indicating the current focus context or mode.

**Example:**
```rs
// Initialize state for rendering a config list with 10 items
let draw_state = ConfigListDrawState {
    config_items: &items,
    cursor: 5,
    scroll: 2,
    focus: "edit",
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_config_buttons](draw_config_buttons.md)
- [config_is_multiline](config_is_multiline.md)
- [ConfigEditorDrawState](ConfigEditorDrawState.md)
- [draw_config_editor](draw_config_editor.md)
- [config_field_help](config_field_help.md)
- [ConfigDetailDrawState](ConfigDetailDrawState.md)
- [draw_config_detail](draw_config_detail.md)
- [draw_config_list](draw_config_list.md)
<!-- OMEN:SEE_ALSO:END -->
