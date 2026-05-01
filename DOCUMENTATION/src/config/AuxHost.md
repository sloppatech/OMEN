## AuxHost

**Syntax:**
```rs
pub struct AuxHost {
    pub host: String,
    pub port: u16,
    pub model: String,
    #[serde(default)]
    pub label: Option<String>,
}
```

**Description:**
Represents the configuration details for an auxiliary host connection. It defines the target address, network port, specific model identifier, and an optional human-readable label.

**Parameters:**
- `host` — The hostname or IP address of the auxiliary server.
- `port` — The TCP/UDP port number to connect on (16-bit unsigned integer).
- `model` — A string identifying the specific model type running on the host.
- `label` — An optional descriptive label for this host; defaults to `None` if omitted in configuration.

**Example:**
```rs
// Minimal usage example initializing an AuxHost struct
let aux = AuxHost {
    host: String::from("192.168.1.50"),
    port: 8080,
    model: String::from("vLLM-0.4"),
    label: Some(String::from("Dev Server")),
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
