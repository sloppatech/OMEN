## TreeView

**Syntax:**
```rs
pub struct TreeView {
    pub root: PathBuf,
    pub nodes: Vec<Node>,
    pub cursor: usize,
    pub scroll: usize,
}
```

**Description:**
Represents the internal state of a tree view component, managing navigation context and display properties.

**Example:**
```rs
let mut tv = TreeView {
    root: PathBuf::from("/"),
    nodes: Vec::new(),
    cursor: 0,
    scroll: 0,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Node](Node.md)
- [NodeKind](NodeKind.md)
- [new](new.md)
- [refresh](refresh.md)
- [scan_dir](scan_dir.md)
- [selected_node](selected_node.md)
- [toggle](toggle.md)
- [move_up](move_up.md)
<!-- OMEN:SEE_ALSO:END -->
