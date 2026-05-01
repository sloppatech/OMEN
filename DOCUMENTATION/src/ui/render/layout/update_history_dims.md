## update_history_dims

**Syntax:**
```rs
pub fn update_history_dims(&mut self, width: u16, height: u16)
```

**Description:**
Updates the stored dimensions for the history view by calculating available space. It subtracts 2 from the provided width and height to account for padding or borders before storing them in internal state variables.

**Parameters:**
- `width` — The current total width of the component in pixels or columns.
- `height` — The current total height of the component in rows or lines.

**Returns:**
None (void function).

**Example:**
```rs
// Initialize a layout object and adjust history dimensions based on terminal size
let mut layout = MyLayout::new();
layout.update_history_dims(80, 24); // Sets last_history_width to 78 and height to 22
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PaneLayoutRenderer](PaneLayoutRenderer.md)
- [default](default.md)
- [new](new.md)
- [clear_background](clear_background.md)
- [build_main_layout](build_main_layout.md)
- [build_content_layout](build_content_layout.md)
- [update_artifact_dims](update_artifact_dims.md)
- [build_main_content_layout](build_main_content_layout.md)
<!-- OMEN:SEE_ALSO:END -->
