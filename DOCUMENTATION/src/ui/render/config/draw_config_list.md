## draw_config_list

**Syntax:**
```rs
pub fn draw_config_list(
    frame: &mut Frame,
    area: Rect,
    state: &ConfigListDrawState,
    theme: &crate::ui::theme::Theme,
)
```

**Description:**
Renders a bordered list widget displaying configuration items with scroll support and dynamic styling based on focus and selection state. It handles headers and truncates long keys for display within the defined area.

**Parameters:**
- `frame` — The rendering context used to draw widgets onto the terminal.
- `area` — The rectangular boundary where the list widget should be rendered.
- `state` — The current UI state containing configuration items, scroll position, cursor index, and focus status.
- `theme` — Provides theme styles for borders, labels, text, and selected items.

**Returns:**
None (void function).

**Example:**
```rs
// Usage within the main render loop or event handler
draw_config_list(
    &mut frame, 
    config_area_rect, 
    &config_state, 
    &theme_manager.current_theme()
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ConfigListDrawState](ConfigListDrawState.md)
- [draw_config_buttons](draw_config_buttons.md)
- [config_is_multiline](config_is_multiline.md)
- [ConfigEditorDrawState](ConfigEditorDrawState.md)
- [draw_config_editor](draw_config_editor.md)
- [config_field_help](config_field_help.md)
- [ConfigDetailDrawState](ConfigDetailDrawState.md)
- [draw_config_detail](draw_config_detail.md)
<!-- OMEN:SEE_ALSO:END -->
