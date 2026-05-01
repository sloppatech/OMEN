## draw_config_picker

**Syntax:**
```rs
pub(crate) fn draw_config_picker(&self, picker: &ConfigPicker, area: Rect, frame: &mut Frame)
```

**Description:**
Renders a configuration picker component within a specified rectangular area using the currently active theme.

**Parameters:**
- `picker` — The configuration picker state containing the title, available options, cursor position, and scroll offset.
- `area` — The rectangular region defining the bounds for the picker rendering.
- `frame` — The mutable render frame context used to execute drawing operations.

**Example:**
```rs
renderer.draw_config_picker(&settings_picker, screen_rect, &mut frame);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_config_view](draw_config_view.md)
- [draw_config_detail](draw_config_detail.md)
- [draw_config_buttons](draw_config_buttons.md)
- [draw_config_editor](draw_config_editor.md)
<!-- OMEN:SEE_ALSO:END -->
