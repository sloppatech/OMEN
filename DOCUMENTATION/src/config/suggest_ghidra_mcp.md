## suggest_ghidra_mcp

**Syntax:**
```rs
pub fn suggest_ghidra_mcp() -> Option<McpServerConfig>
```

**Description:**
Detects if Wine is available and searches for the Ghidra MCP server executable at predefined Windows or Wine paths. Returns a configured `McpServerConfig` if found, otherwise returns a placeholder configuration with the expected command but disabled status.

**Parameters:**
None

**Returns:**
An `Option<McpServerConfig>` containing either a valid configuration if the server is located, or a default placeholder configuration if Wine exists but the executable is missing.

**Example:**
```rs
// Attempt to get suggested Ghidra MCP configuration
if let Some(config) = McpServerConfig::suggest_ghidra_mcp() {
    println!("Detected config: {}", config.name);
} else {
    println!("Wine not detected or search failed without placeholder.");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpTransport](McpTransport.md)
- [McpServerConfig](McpServerConfig.md)
- [detect_wine](detect_wine.md)
- [McpConfig](McpConfig.md)
- [default](default.md)
- [Config](Config.md)
- [SelfModConfig](SelfModConfig.md)
- [default](default_2.md)
<!-- OMEN:SEE_ALSO:END -->
