## scan_dir

**Syntax:**
```rs
fn scan_dir(&mut self, path: &Path, depth: usize, expanded_paths: &[PathBuf])
```

**Description:**
Recursively scans the specified directory and its subdirectories to populate the tree view nodes. It respects an expansion state list and filters hidden files when traversing nested directories.

**Parameters:**
- `path` — The root path of the directory to scan.
- `depth` — The current recursion depth level in the tree structure.
- `expanded_paths` — A list of paths that should be treated as expanded, forcing their children to be scanned immediately.

**Returns:**
None (void).

**Example:**
```rs
// Usage within a method:
tree_view.scan_dir(&Path::new("/usr/local"), 0, &[]);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [NodeKind](NodeKind.md)
- [Node](Node.md)
- [TreeView](TreeView.md)
- [new](new.md)
- [refresh](refresh.md)
- [selected_node](selected_node.md)
- [toggle](toggle.md)
- [move_up](move_up.md)
<!-- OMEN:SEE_ALSO:END -->
