## McpConfig

**Syntax:**
```rs
pub struct McpConfig {
    #[serde(default)]
    pub servers: Vec<McpServerConfig>,
}
```

**Description:**
Represents the root configuration structure for MCP server connections, containing an optional list of server definitions.

**Example:**
```rs
let config = McpConfig {
    servers: vec![],
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpServerConfig](McpServerConfig.md)
- [McpTransport](McpTransport.md)
- [default](default.md)
- [detect_wine](detect_wine.md)
- [suggest_ghidra_mcp](suggest_ghidra_mcp.md)
- [Config](Config.md)
- [SelfModConfig](SelfModConfig.md)
- [default](default_2.md)
<!-- OMEN:SEE_ALSO:END -->
