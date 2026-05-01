## draw_config_editor

**Syntax:**
```rs
pub fn draw_config_editor(
    frame: &mut Frame,
    area: Rect,
    state: &ConfigEditorDrawState,
    theme: &crate::ui::theme::Theme,
);
```

**Description:**
Renders the configuration editor widget within a specified screen area, handling text wrapping, scrolling logic for multiline content, and cursor positioning based on the current edit state.

**Parameters:**
- `frame` — The rendering frame used to draw widgets and set cursors.
- `area` — The rectangular region (`Rect`) where the editor should be drawn.
- `state` — A reference to `ConfigEditorDrawState` containing the active edit field, buffer text, cursor position, and scroll offset.
- `theme` — A reference to the theme object providing styling information (e.g., text color).

**Returns:**
None (void function).

**Example:**
```rs
// Usage within a render loop
draw_config_editor(
    frame,
    Rect::new(x, y, width, height),
    &editor_state,
    theme,
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [config_is_multiline](config_is_multiline.md)
- [ConfigEditorDrawState](ConfigEditorDrawState.md)
- [draw_config_buttons](draw_config_buttons.md)
- [config_field_help](config_field_help.md)
- [ConfigDetailDrawState](ConfigDetailDrawState.md)
- [draw_config_detail](draw_config_detail.md)
- [ConfigListDrawState](ConfigListDrawState.md)
- [draw_config_list](draw_config_list.md)
<!-- OMEN:SEE_ALSO:END -->
