## set_pane_visible

**Syntax:**
```rs
pub fn set_pane_visible(&mut self, pane: PaneId, visible: bool)
```

**Description:**
Updates the visibility state of a specific UI pane based on the provided `PaneId`. If hiding the currently focused pane causes it to disappear, this function automatically shifts focus to the Input mode.

**Parameters:**
- `pane` — The identifier (`PaneId`) of the UI component (e.g., Terminal, Artifacts, Tree) to toggle.
- `visible` — A boolean flag indicating whether the specified pane should be shown (`true`) or hidden (`false`).

**Example:**
```rs
// Hide the terminal pane and ensure focus moves if it was active
ui.set_pane_visible(PaneId::Terminal, false);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PaneId](PaneId.md)
- [set_focus](set_focus.md)
- [UiChromeState](UiChromeState.md)
- [default](default.md)
- [from_config](from_config.md)
- [toggle_pane](toggle_pane.md)
<!-- OMEN:SEE_ALSO:END -->
