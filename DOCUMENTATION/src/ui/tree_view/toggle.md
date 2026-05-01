## toggle

**Syntax:**
```rs
pub fn toggle(&mut self)
```

**Description:**
Toggles the expansion state of the currently selected directory node. If expanded, it collapses the directory and its children; if collapsed, it expands it. The tree view is re-scanned to reflect the change while preserving other expanded nodes.

**Parameters:**
- None

**Returns:**
None (void procedure).

**Example:**
```rs
// Assuming `tree_view` is an instance of TreeView
view.toggle(); // Toggles the expansion state of the node at tree_view.cursor
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [NodeKind](NodeKind.md)
- [scan_dir](scan_dir.md)
- [Node](Node.md)
- [TreeView](TreeView.md)
- [new](new.md)
- [refresh](refresh.md)
- [selected_node](selected_node.md)
- [move_up](move_up.md)
<!-- OMEN:SEE_ALSO:END -->
