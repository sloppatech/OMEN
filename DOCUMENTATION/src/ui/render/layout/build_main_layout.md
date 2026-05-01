## build_main_layout

**Syntax:**
```rs
pub fn build_main_layout(&self, area: Rect) -> Rc<[Rect]> {
    Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(self.menu_height),
            Constraint::Min(0),
            Constraint::Length(self.status_height),
        ])
        .split(area)
}
```

**Description:**
Calculates and splits a given rectangular area into three distinct regions arranged vertically: the menu bar, the main content area, and the status bar.

**Parameters:**
- `area` — The total rectangular region to be partitioned into sub-regions.

**Returns:**
An immutable reference-counted array of `Rect` objects representing the calculated dimensions for the menu, content, and status areas respectively.

**Example:**
```rs
let rects = layout.build_main_layout(total_area);
// rects[0] -> Menu region
// rects[1] -> Content region (expands to fill remaining space)
// rects[2] -> Status bar region
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default](default.md)
- [PaneLayoutRenderer](PaneLayoutRenderer.md)
- [new](new.md)
- [clear_background](clear_background.md)
- [build_content_layout](build_content_layout.md)
- [update_history_dims](update_history_dims.md)
- [update_artifact_dims](update_artifact_dims.md)
- [build_main_content_layout](build_main_content_layout.md)
<!-- OMEN:SEE_ALSO:END -->
