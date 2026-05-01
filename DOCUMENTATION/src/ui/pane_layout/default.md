## default

**Syntax:**
```rs
fn default() -> Self { ... }
```

**Description:**
Creates and returns a new instance of the PaneLayout with default visibility settings for all UI panels initialized to false except artifacts, tree, and debug panes which are enabled.

**Parameters:**
None - this is a no-argument constructor function.

**Returns:**
A new `PaneLayout` struct with default configuration values including:
- Visibility flags set (show_artifacts, show_tree, show_debug = true; others false)
- Cursor and scroll positions initialized to 0
- TreeView created with current working directory or "." fallback

**Example:**
```rs
// Create default pane layout configuration
let layout = PaneLayout::default();
assert!(layout.show_terminal == false);
assert!(layout.show_artifacts == true);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [PaneLayoutState](PaneLayoutState.md)
- [from_config](from_config.md)
<!-- OMEN:SEE_ALSO:END -->
