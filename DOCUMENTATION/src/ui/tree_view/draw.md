## draw

**Syntax:**
```rs
pub fn draw(&mut self, area: Rect, buf: &mut TuiBuf, focused: bool, theme: &theme::Theme)
```

**Description:**
Renders the file tree view within a bordered block, managing scroll offsets and cursor visibility. It iterates through visible nodes to display their names with appropriate icons and indentation based on their depth and expansion state.

**Parameters:**
- `area` — The rectangular region where the widget should be drawn.
- `buf` — A mutable reference to the buffer used for rendering characters and styles.
- `focused` — Indicates whether the view currently has keyboard focus, affecting border and selection styling.
- `theme` — Provides theme-specific colors for borders, text, and selected items.

**Example:**
```rs
// minimal usage example
tree_view.draw(rect, buffer, true, &theme);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [NodeKind](NodeKind.md)
- [Node](Node.md)
- [TreeView](TreeView.md)
- [new](new.md)
- [refresh](refresh.md)
- [scan_dir](scan_dir.md)
- [selected_node](selected_node.md)
- [toggle](toggle.md)
<!-- OMEN:SEE_ALSO:END -->
