## PaneId

**Syntax:**
```rs
pub enum PaneId {
    Terminal,
    Artifacts,
    Tree,
    Debug,
    Host,
    Security,
    Help,
    Sessions,
    McpServers,
    Config,
    Plan,
    Health,
}
```

**Description:**  
Defines the unique identifiers for available UI panes in the application's chrome layout. Each variant corresponds to a specific functional area such as terminal output, session management, or system health monitoring.

**Parameters:**  
None (enum definition).

**Returns:**  
N/A (enumeration type only).

**Example:**
```rs
// Selecting the Terminal pane in UI logic
let active_pane = PaneId::Terminal;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [UiChromeState](UiChromeState.md)
- [default](default.md)
- [from_config](from_config.md)
- [set_focus](set_focus.md)
- [set_pane_visible](set_pane_visible.md)
- [toggle_pane](toggle_pane.md)
<!-- OMEN:SEE_ALSO:END -->
