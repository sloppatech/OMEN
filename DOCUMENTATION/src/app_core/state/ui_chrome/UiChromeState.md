## UiChromeState

**Syntax:**
```rs
pub struct UiChromeState {
    pub focus: Focus,
    pub last_center_focus: Focus,
    pub last_right_focus: Focus,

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

    pub help_scroll: u16,
    pub mcp_cursor: usize,
}
```

**Description:**
Holds the current state of the user interface chrome, including focus tracking, visibility flags for various panels, and scroll/cursor positions. It acts as the central data model for rendering conditional UI elements.

**Parameters:**
- `focus` — The currently active focus area (e.g., terminal, tree).
- `last_center_focus` — Tracks the previous focus state in the center pane.
- `last_right_focus` — Tracks the previous focus state in the right pane.
- `show_terminal` — Controls visibility of the terminal panel.
- `show_artifacts` — Controls visibility of the artifacts panel.
- `show_tree` — Controls visibility of the file/project tree.
- `show_debug` — Controls visibility of the debug console.
- `show_host` — Controls visibility of host information.
- `show_security` — Controls visibility of security logs/panels.
- `show_help` — Controls visibility of the help documentation.
- `show_sessions` — Controls visibility of active sessions list.
- `show_mcp_servers` — Controls visibility of MCP server status.
- `show_config` — Controls visibility of configuration settings.
- `show_plan` — Controls visibility of task/execution plans.
- `show_health` — Controls visibility of system health metrics.
- `help_scroll` — Current vertical scroll offset for the help panel.
- `mcp_cursor` — Current cursor index within the MCP server list.

**Returns:**
N/A (Struct definition only).

**Example:**
```rs
// Initialize a new state with terminal visible and default focus
let mut state = UiChromeState {
    focus: Focus::Terminal,
    last_center_focus: Focus::None,
    last_right_focus: Focus::None,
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
    help_scroll: 0,
    mcp_cursor: 0,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PaneId](PaneId.md)
- [default](default.md)
- [from_config](from_config.md)
- [set_focus](set_focus.md)
- [set_pane_visible](set_pane_visible.md)
- [toggle_pane](toggle_pane.md)
<!-- OMEN:SEE_ALSO:END -->
