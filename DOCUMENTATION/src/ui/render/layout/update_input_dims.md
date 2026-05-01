## update_input_dims

**Syntax:**
```rs
update_input_dims(&mut self, width: u16, height: u16)
```

**Description:**
Updates the internal state variables tracking the dimensions of the last processed input element. The stored values are adjusted by subtracting 2 from both the provided width and height.

**Parameters:**
- `width` — The current width dimension of the input area.
- `height` — The current height dimension of the input area.

**Example:**
```rs
let mut layout = Layout::new();
layout.update_input_dims(100, 50); // Sets last dimensions to (98, 48)
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PaneLayoutRenderer](PaneLayoutRenderer.md)
- [default](default.md)
- [new](new.md)
- [clear_background](clear_background.md)
- [build_main_layout](build_main_layout.md)
- [build_content_layout](build_content_layout.md)
- [update_history_dims](update_history_dims.md)
- [update_artifact_dims](update_artifact_dims.md)
<!-- OMEN:SEE_ALSO:END -->
