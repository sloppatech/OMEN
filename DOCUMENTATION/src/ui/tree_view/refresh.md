## refresh

**Syntax:**
```rs
pub fn refresh(&mut self)
```

**Description:**
Reloads the node list by rescanning the root directory and restores the previously expanded state for directories. It also ensures the cursor and scroll positions remain within valid bounds after the reload.

**Parameters:**
None.

**Example:**
```rs
// Refreshes the tree view to reflect current file system changes
tree_view.refresh();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [NodeKind](NodeKind.md)
- [scan_dir](scan_dir.md)
- [Node](Node.md)
- [TreeView](TreeView.md)
- [new](new.md)
- [selected_node](selected_node.md)
- [toggle](toggle.md)
- [move_up](move_up.md)
<!-- OMEN:SEE_ALSO:END -->
