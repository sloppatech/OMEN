## build_main_content_layout

**Syntax:**
```rs
pub fn build_main_content_layout(&self, area: Rect, show_tree: bool, show_artifacts: bool) -> Rc<[Rect]>
```

**Description:**
Calculates horizontal layout constraints and splits the provided area into sub-regions based on component visibility flags.

**Parameters:**
- `area` — The bounding rectangle to divide into sub-rectangles.
- `show_tree` — If true, reserves 20% of the width for a tree view pane.
- `show_artifacts` — If true, reserves 40% of the width for an artifacts pane.

**Returns:**
A reference-counted slice containing the calculated sub-rectangles in horizontal order.

**Example:**
```rs
let rects = self.build_main_content_layout(screen_area, false, true);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default](default.md)
- [new](new.md)
- [PaneLayoutRenderer](PaneLayoutRenderer.md)
- [clear_background](clear_background.md)
- [build_main_layout](build_main_layout.md)
- [build_content_layout](build_content_layout.md)
- [update_history_dims](update_history_dims.md)
- [update_artifact_dims](update_artifact_dims.md)
<!-- OMEN:SEE_ALSO:END -->
