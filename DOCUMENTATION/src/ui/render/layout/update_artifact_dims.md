## update_artifact_dims

**Syntax:**
```rs
pub fn update_artifact_dims(&mut self, width: u16, height: u16)
```

**Description:**
Updates the internal dimensions for the last artifact by subtracting 2 from the provided width and height. This calculation ensures the dimensions do not become negative if the input values are less than or equal to 2.

**Parameters:**
- `width` — The new total width of the area, used to calculate the adjusted artifact width.
- `height` — The new total height of the area, used to calculate the adjusted artifact height.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PaneLayoutRenderer](PaneLayoutRenderer.md)
- [default](default.md)
- [new](new.md)
- [clear_background](clear_background.md)
- [build_main_layout](build_main_layout.md)
- [build_content_layout](build_content_layout.md)
- [update_history_dims](update_history_dims.md)
- [build_main_content_layout](build_main_content_layout.md)
<!-- OMEN:SEE_ALSO:END -->
