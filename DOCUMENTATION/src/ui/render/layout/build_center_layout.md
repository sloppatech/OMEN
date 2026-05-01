## build_center_layout

**Syntax:**
```rs
pub fn build_center_layout(&self, area: Rect, input_buffer: &str) -> Rc<[Rect]>
```

**Description:**
Calculates the height required for an input buffer and splits the provided layout area into a vertical arrangement. It returns two rectangular regions: the first represents the remaining space (minimum constraint), and the second corresponds to the calculated input field height.

**Parameters:**
- `area` — The total `Rect` available for splitting into sub-layouts.
- `input_buffer` — A string slice containing the text used to determine the required vertical space.

**Returns:**
An owned reference-counted slice (`Rc<[Rect]>`) containing two rectangles: `[remaining_space_rect, input_field_rect]`.

**Example:**
```rs
let layout_areas = self.build_center_layout(target_area, "Enter command...");
// layout_areas[0] is the top area, layout_areas[1] contains the input field.
```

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
