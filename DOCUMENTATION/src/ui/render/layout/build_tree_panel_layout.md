## build_tree_panel_layout

**Syntax:**
```rs
pub fn build_tree_panel_layout(&self, area: Rect) -> Rc<[Rect]>
```

**Description:**
Splits the given rectangular area into two vertical sections: a tree panel and a tool pane. Returns an array of rectangles representing each section's layout dimensions.

**Parameters:**
- `area` — The available drawing area to be split into layout sections

**Returns:**
A reference-counted array of Rectangles where index 0 is the tree panel area and index 1 is the tool pane area.

**Example:**
```rs
let areas = build_tree_panel_layout(Rect::new(100, 200));
// areas[0] = tree section, areas[1] = tool pane section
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
