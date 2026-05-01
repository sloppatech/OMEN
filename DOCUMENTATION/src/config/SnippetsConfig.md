## SnippetsConfig

**Syntax:**
```rs
pub struct SnippetsConfig {
    pub enabled: bool,
}
```

**Description:**
Configuration structure enabling or disabling snippet expansion when typing `/name` in the input field.

**Example:**
```rs
let config = SnippetsConfig { enabled: true };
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
