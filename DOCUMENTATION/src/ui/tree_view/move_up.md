## move_up

**Syntax:**
```rs
pub fn move_up(&mut self)
```

**Description:**
Decrements the cursor index by one if it is greater than zero, moving the selection up in the list.

**Example:**
```rs
// Move selection up one item
tree_view.move_up();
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
