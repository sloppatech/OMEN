## new

**Syntax:**
```rs
pub fn new(root: PathBuf) -> Self
```

**Description:**
Creates a new `TreeView` instance initialized with the specified root directory path and refreshes its internal node list to display the file system contents.

**Parameters:**
- `root` — The `PathBuf` representing the starting directory for the tree view.

**Returns:**
A fully constructed `Self` (TreeView) object ready for use.

**Example:**
```rs
let path = std::path::PathBuf::from("/home/user/docs");
let mut tree_view = TreeView::new(path);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [refresh](refresh.md)
- [NodeKind](NodeKind.md)
- [Node](Node.md)
- [TreeView](TreeView.md)
- [scan_dir](scan_dir.md)
- [selected_node](selected_node.md)
- [toggle](toggle.md)
- [move_up](move_up.md)
<!-- OMEN:SEE_ALSO:END -->
