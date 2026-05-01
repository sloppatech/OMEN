## McpServerStatus

**Syntax:**
```rs
pub enum McpServerStatus {
    Disconnected,
    Connecting,
    Connected { server_info: String, tool_count: usize },
    Error(String),
}
```

**Description:**
Represents the various connection states of an MCP (Model Context Protocol) server. This enumeration is used to track whether the server is currently disconnected, in the process of connecting, successfully connected with metadata, or encountering a specific error condition.

**Parameters:**
- `Connected` variant — Contains `server_info` (a String describing the server) and `tool_count` (the number of available tools as usize).
- `Error` variant — Contains a String describing the nature of the failure.

**Example:**
```rs
// Check if the server is currently connected with tools
match status {
    McpServerStatus::Connected { tool_count, .. } => println!("Tools available: {}", tool_count),
    McpServerStatus::Error(msg) => eprintln!("Connection failed: {}", msg),
    _ => {} // Handle Disconnected or Connecting if needed
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpServerState](McpServerState.md)
- [MCPClientManager](MCPClientManager.md)
- [new](new.md)
- [get_ui_states_sync](get_ui_states_sync.md)
- [set_registry](set_registry.md)
- [refresh_registry](refresh_registry.md)
- [load_from_config](load_from_config.md)
- [connect_server](connect_server.md)
<!-- OMEN:SEE_ALSO:END -->
