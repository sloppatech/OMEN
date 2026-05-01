## build_content_layout

**Syntax:**
```rs
pub fn build_content_layout(&self, area: Rect, show_terminal: bool) -> Rc<[Rect]>
```

**Description:**
Calculates and returns a list of layout rectangles based on the provided `area` and visibility flag. If `show_terminal` is true, it splits the area vertically into a flexible content section and a fixed 10-unit terminal footer; otherwise, it returns the original area as a single rectangle.

**Parameters:**
- `area` — The total rectangular area available for layout calculation.
- `show_terminal` — A boolean flag indicating whether to reserve space at the bottom for a terminal interface (height of 10 units).

**Returns:**
An immutable reference-counted slice (`Rc<[Rect]>`) containing the calculated sub-regions: two rectangles if `show_terminal` is true, or a single rectangle matching the input area otherwise.

**Example:**
```rs
// Assuming show_terminal is true and area covers 20x10 units
let layout = renderer.build_content_layout(area, true);
// Result: Rc<[Rect]> containing [content_area (height 10), terminal_area (height 10)]
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default](default.md)
- [PaneLayoutRenderer](PaneLayoutRenderer.md)
- [new](new.md)
- [clear_background](clear_background.md)
- [build_main_layout](build_main_layout.md)
- [update_history_dims](update_history_dims.md)
- [update_artifact_dims](update_artifact_dims.md)
- [build_main_content_layout](build_main_content_layout.md)
<!-- OMEN:SEE_ALSO:END -->
