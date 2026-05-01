## default

**Syntax:**
```rs
fn default() -> Self
```

**Description:**
Initializes a new instance of the layout configuration with standard default dimensions for menus, status bars, and history artifacts.

**Parameters:**
- None

**Returns:**
A `Self` (Layout) struct populated with predefined default values for UI sizing.

**Example:**
```rs
let config = Layout::default();
assert!(config.menu_height == 1);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PaneLayoutRenderer](PaneLayoutRenderer.md)
- [new](new.md)
- [clear_background](clear_background.md)
- [build_main_layout](build_main_layout.md)
- [build_content_layout](build_content_layout.md)
- [update_history_dims](update_history_dims.md)
- [update_artifact_dims](update_artifact_dims.md)
- [build_main_content_layout](build_main_content_layout.md)
<!-- OMEN:SEE_ALSO:END -->
