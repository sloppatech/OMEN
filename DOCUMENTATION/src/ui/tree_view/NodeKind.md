## NodeKind

**Syntax:**
```rs
pub enum NodeKind {
    File,
    Dir { expanded: bool },
}
```

**Description:**
Defines the type of a node within the tree view component. Distinguishes between file nodes and directory nodes that maintain an expansion state.

**Example:**
```rs
let kind = NodeKind::Dir { expanded: true };
match kind {
    NodeKind::File => process_file(),
    NodeKind::Dir { .. } => open_directory(),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Node](Node.md)
- [TreeView](TreeView.md)
- [new](new.md)
- [refresh](refresh.md)
- [scan_dir](scan_dir.md)
- [selected_node](selected_node.md)
- [toggle](toggle.md)
- [move_up](move_up.md)
<!-- OMEN:SEE_ALSO:END -->
