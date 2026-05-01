## draw_config_buttons

**Syntax:**
```rs
pub fn draw_config_buttons(
    frame: &mut Frame,
    area: Rect,
    config_focus: &str,
    config_button_cursor: usize,
    config_restart_required: bool,
    theme: &crate::ui::theme::Theme,
);
```

**Description:**
Renders a bordered action panel containing "Save all", "Discard", and "Close" buttons within the specified area. It dynamically highlights the active button based on focus state and appends an asterisk to "Save all" if a restart is required for configuration changes.

**Parameters:**
- `frame` — The rendering context used to draw widgets.
- `area` — The rectangular region where the action panel should be drawn.
- `config_focus` — A string indicating current focus; `"Buttons"` activates button highlighting and border styles.
- `config_button_cursor` — Index (0–2) of the currently selected button among the three actions.
- `config_restart_required` — Boolean flag that triggers a restart warning message and marks "Save all" with an asterisk.
- `theme` — The active theme providing colors for borders, text, and selection states.

**Returns:**
None (void function).

**Example:**
```rs
// Render the config buttons panel in the center of the terminal window
draw_config_buttons(
    &mut frame,
    Rect::new(0, 0, 40, 15),
    "Buttons",
    1, // Highlighting "Discard"
    false,
    &theme_manager.active_theme(),
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [config_is_multiline](config_is_multiline.md)
- [ConfigEditorDrawState](ConfigEditorDrawState.md)
- [draw_config_editor](draw_config_editor.md)
- [config_field_help](config_field_help.md)
- [ConfigDetailDrawState](ConfigDetailDrawState.md)
- [draw_config_detail](draw_config_detail.md)
- [ConfigListDrawState](ConfigListDrawState.md)
- [draw_config_list](draw_config_list.md)
<!-- OMEN:SEE_ALSO:END -->
