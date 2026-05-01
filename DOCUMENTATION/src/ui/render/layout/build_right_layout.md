## build_right_layout

**Syntax:**
```rs
pub fn build_right_layout(&self, area: Rect, show_debug: bool) -> Rc<[Rect]>
```

**Description:**
Calculates the layout configuration for the right side of the UI based on a given rectangular area. If debug mode is enabled, it splits the area into vertical sections with 70% and 30% constraints; otherwise, it returns the area as a single unit.

**Parameters:**
- `area` — The source rectangle defining the total available space for the layout.
- `show_debug` — A boolean flag indicating whether to apply debug splitting logic or return the raw area.

**Returns:**
A reference-counted pointer (`Rc`) to an array of rectangles representing the calculated layout regions.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default](default.md)
- [PaneLayoutRenderer](PaneLayoutRenderer.md)
- [new](new.md)
- [clear_background](clear_background.md)
- [build_main_layout](build_main_layout.md)
- [build_content_layout](build_content_layout.md)
- [update_history_dims](update_history_dims.md)
- [update_artifact_dims](update_artifact_dims.md)
<!-- OMEN:SEE_ALSO:END -->
