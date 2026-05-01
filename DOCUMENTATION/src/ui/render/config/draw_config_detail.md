## draw_config_detail

**Syntax:**
```rs
pub fn draw_config_detail(
    frame: &mut Frame,
    area: Rect,
    state: &ConfigDetailDrawState,
    theme: &crate::ui::theme::Theme,
)
```

**Description:**
Renders a bordered detail panel displaying the currently selected configuration item's key, value, description, and usage hints. The panel updates its title and border style based on the selection state and editor focus.

**Parameters:**
- `frame` — Reference to the rendering frame used to draw widgets within the layout area.
- `area` — The rectangular region where the detail block will be rendered.
- `state` — Contains the list of configuration items, current cursor index, focus status ("Editor" or otherwise), and editing mode flag.
- `theme` — Provides styling rules for text, borders, and active/inactive states used to format the panel.

**Returns:**
(None; this is a void procedure that modifies the UI frame.)

**Example:**
```rs
// Minimal usage within a render loop
draw_config_detail(
    &mut frame,
    Rect::new(10, 5, 40, 20),
    &config_state.detail_draw_state(),
    &app.theme
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [config_field_help](config_field_help.md)
- [ConfigDetailDrawState](ConfigDetailDrawState.md)
- [draw_config_buttons](draw_config_buttons.md)
- [config_is_multiline](config_is_multiline.md)
- [ConfigEditorDrawState](ConfigEditorDrawState.md)
- [draw_config_editor](draw_config_editor.md)
- [ConfigListDrawState](ConfigListDrawState.md)
- [draw_config_list](draw_config_list.md)
<!-- OMEN:SEE_ALSO:END -->
