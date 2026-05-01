## selected_node

**Syntax:**
```rs
pub fn selected_node(&self) -> Option<&Node>
```

**Description:**
Returns a reference to the currently selected node in the tree view, or `None` if no node is selected. The selection is determined by the current cursor position within the internal nodes list.

**Parameters:**
- None

**Returns:**
An optional reference (`Option<&Node>`) to the selected `Node`. Returns `Some(&Node)` if a valid index exists at the cursor, otherwise returns `None`.

**Example:**
```rs
if let Some(node) = tree_view.selected_node() {
    println!("Selected node ID: {}", node.id());
} else {
    println!("No node is currently selected.");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Node](Node.md)
- [NodeKind](NodeKind.md)
- [TreeView](TreeView.md)
- [new](new.md)
- [refresh](refresh.md)
- [scan_dir](scan_dir.md)
- [toggle](toggle.md)
- [move_up](move_up.md)
<!-- OMEN:SEE_ALSO:END -->
