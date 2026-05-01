## set_focus

**Syntax:**
```rs
pub fn set_focus(&mut self, focus: Focus)
```

**Description:**
Adjusts the current UI focus to the requested pane while clamping it to only visible panes. It also updates internal tracking variables (`last_center_focus` or `last_right_focus`) based on the resulting target.

**Parameters:**
- `focus` — The desired `Focus` state (e.g., Tree, Artifact, Debug, Chat, Input).

**Example:**
```rs
// Switch focus to the debug pane if it is enabled
ui_state.set_focus(Focus::Debug);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PaneId](PaneId.md)
- [UiChromeState](UiChromeState.md)
- [default](default.md)
- [from_config](from_config.md)
- [set_pane_visible](set_pane_visible.md)
- [toggle_pane](toggle_pane.md)
<!-- OMEN:SEE_ALSO:END -->
