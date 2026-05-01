## UiConfig

**Syntax:**
```rs
pub struct UiConfig {
    pub show_tree: bool,
    pub show_artifacts: bool,
    pub show_terminal: bool,
    pub show_debug: bool,
    pub show_host: bool,
    pub theme: String,
    #[serde(default = "defaults::default_log_level")]
    pub log_level: String,
}
```

**Description:**
Represents the configuration settings for the user interface and logging behavior of the application. It defines visibility toggles for various UI panels, the active visual theme, and the verbosity level for logs.

**Parameters:**
- `show_tree` — Enables or disables the display of the project tree view.
- `show_artifacts` — Enables or disables the display of build artifacts.
- `show_terminal` — Enables or disables the embedded terminal pane.
- `show_debug` — Toggles the visibility of debug-specific UI elements.
- `show_host` — Controls whether host information is displayed in the interface.
- `theme` — Specifies the name of the active visual theme (e.g., "dark", "light").
- `log_level` — Sets the logging verbosity level; defaults to a standard threshold if not specified.

**Returns:**
None (Struct definition).

**Example:**
```rs
let config = UiConfig {
    show_tree: true,
    show_artifacts: false,
    show_terminal: true,
    show_debug: false,
    show_host: true,
    theme: "dark".to_string(),
    log_level: String::new(), // Defaults applied by serde
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpTransport](McpTransport.md)
- [McpServerConfig](McpServerConfig.md)
- [McpConfig](McpConfig.md)
- [default](default.md)
- [detect_wine](detect_wine.md)
- [suggest_ghidra_mcp](suggest_ghidra_mcp.md)
- [Config](Config.md)
- [SelfModConfig](SelfModConfig.md)
<!-- OMEN:SEE_ALSO:END -->
