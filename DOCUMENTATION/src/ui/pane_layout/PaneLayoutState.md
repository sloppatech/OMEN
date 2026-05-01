## PaneLayoutState

**Syntax:**
```rs
pub struct PaneLayoutState {
    pub show_terminal: bool,
    pub show_artifacts: bool,
    pub show_tree: bool,
    pub show_debug: bool,
    pub show_host: bool,
    pub show_security: bool,
    pub show_help: bool,
    pub show_sessions: bool,
    pub show_mcp_servers: bool,
    pub show_config: bool,
    pub show_plan: bool,
    pub show_health: bool,
    pub mcp_cursor: usize,
    pub help_scroll: u16,
    pub health_scroll: u16,
    pub tree: TreeView,
}
```

**Description:**
Represents the persistent state of a UI pane layout, tracking visibility toggles for various panels (e.g., terminal, debug, security) and managing scroll positions for help and health views. It also stores the cursor position within the MCP servers list and references an associated `TreeView` instance.

**Parameters:**
- None (Struct definition only).

**Returns:**
None (Data type definition).

**Example:**
```rs
// Initialize a new PaneLayoutState with default visibility settings
let state = PaneLayoutState {
    show_terminal: true,
    show_artifacts: false,
    show_tree: true,
    show_debug: false,
    show_host: false,
    show_security: false,
    show_help: false,
    show_sessions: false,
    show_mcp_servers: false,
    show_config: false,
    show_plan: false,
    show_health: false,
    mcp_cursor: 0,
    help_scroll: 0,
    health_scroll: 0,
    tree: default_tree_view(), // Assuming a constructor or constant exists
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default](default.md)
- [new](new.md)
- [from_config](from_config.md)
<!-- OMEN:SEE_ALSO:END -->
