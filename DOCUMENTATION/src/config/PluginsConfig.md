## PluginsConfig

**Syntax:**
```rs
pub struct PluginsConfig {
    /// Enable loading of plugin tools from ~/.config/omen/plugins/*.yaml
    pub enabled: bool,
}
```

**Description:**
Configuration structure for managing plugin tool settings. The `enabled` flag determines whether the system loads plugins from the user's configuration directory (`~/.config/omen/plugins`).

**Example:**
```rs
let config = PluginsConfig {
    enabled: true,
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
