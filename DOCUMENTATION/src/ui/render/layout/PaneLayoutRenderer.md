## PaneLayoutRenderer

**Syntax:**
```rs
pub struct PaneLayoutRenderer {
    pub menu_height: u16,
    pub status_height: u16,
    pub last_history_width: u16,
    pub last_history_height: u16,
    pub last_artifact_width: u16,
    pub last_artifact_height: u16,
}
```

**Description:**
Represents the layout configuration for a pane renderer, storing dimensions for menu and status bars as well as cached dimensions from the previous render cycle.

**Fields:**
- `menu_height` — The height of the menu bar in pixels.
- `status_height` — The height of the status bar in pixels.
- `last_history_width` — The width of the history pane from the last layout calculation.
- `last_history_height` — The height of the history pane from the last layout calculation.
- `last_artifact_width` — The width of the artifact pane from the last layout calculation.
- `last_artifact_height` — The height of the artifact pane from the last layout calculation.

**Example:**
```rs
// Initialize a default layout renderer with standard dimensions
let mut renderer = PaneLayoutRenderer {
    menu_height: 20,
    status_height: 15,
    last_history_width: 300,
    last_history_height: 400,
    last_artifact_width: 500,
    last_artifact_height: 600,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default](default.md)
- [new](new.md)
- [clear_background](clear_background.md)
- [build_main_layout](build_main_layout.md)
- [build_content_layout](build_content_layout.md)
- [update_history_dims](update_history_dims.md)
- [update_artifact_dims](update_artifact_dims.md)
- [build_main_content_layout](build_main_content_layout.md)
<!-- OMEN:SEE_ALSO:END -->
