## Node

**Syntax:**
```rs
pub struct Node {
    pub path: PathBuf,
    pub name: String,
    pub kind: NodeKind,
    pub depth: usize,
}
```

**Description:**
Represents a single entry in the tree view hierarchy, containing metadata about its file system location and classification.

**Example:**
```rs
let node = Node {
    path: PathBuf::from("/data"),
    name: "documents".into(),
    kind: NodeKind::Folder,
    depth: 1,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [NodeKind](NodeKind.md)
- [TreeView](TreeView.md)
- [new](new.md)
- [refresh](refresh.md)
- [scan_dir](scan_dir.md)
- [selected_node](selected_node.md)
- [toggle](toggle.md)
- [move_up](move_up.md)
<!-- OMEN:SEE_ALSO:END -->
