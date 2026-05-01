## McpServerConfig

**Syntax:**
```rs
pub struct McpServerConfig {
    pub name: String,
    #[serde(default)]
    pub command: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub transport: McpTransport,
    /// Base URL for SSE transport (e.g. "http://192.168.1.10:8081")
    #[serde(default)]
    pub url: Option<String>,
    /// Override the Host header for SSE requests. Set this when the remote server
    /// uses TrustedHostMiddleware and only trusts its local address
    /// (e.g. "127.0.0.1:8081" when the bridge runs on another machine).
    #[serde(default)]
    pub host_header: Option<String>,
    #[serde(default)]
    pub enabled: bool,
}
```

**Description:**
Represents the configuration settings for an MCP server instance, defining its execution parameters and transport protocol details. It handles both command-based execution and SSE transport scenarios.

**Parameters:**
- `name` — Unique identifier or display name for this server configuration.
- `command` — The executable binary to run (default: empty string).
- `args` — List of arguments passed to the command during execution.
- `transport` — Specifies the communication protocol used by the server (`McpTransport`).
- `url` — Base URL for SSE transport connections, required when using streaming events.
- `host_header` — Optional override for the HTTP Host header in SSE requests; useful when the remote server enforces strict host validation.
- `enabled` — Boolean flag indicating whether this configuration is currently active.

**Returns:**
N/A (Struct definition).

**Example:**
```rs
// Minimal usage example configuring an enabled SSE server
let config = McpServerConfig {
    name: String::from("MyMcpServer"),
    command: String::new(),
    args: Vec::new(),
    transport: McpTransport::Sse,
    url: Some(String::from("http://192.168.1.10:8081")),
    host_header: None,
    enabled: true,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpTransport](McpTransport.md)
- [McpConfig](McpConfig.md)
- [default](default.md)
- [detect_wine](detect_wine.md)
- [suggest_ghidra_mcp](suggest_ghidra_mcp.md)
- [Config](Config.md)
- [SelfModConfig](SelfModConfig.md)
- [default](default_2.md)
<!-- OMEN:SEE_ALSO:END -->
