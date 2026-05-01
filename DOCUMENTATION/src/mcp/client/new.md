## new

**Syntax:**
```rs
pub fn new(config: McpServerConfig, event_bus: Option<Arc<crate::app_core::bus::EventBus>>) -> Self
```

**Description:**
Creates a new instance of the MCP client with the provided server configuration and an optional event bus. Initializes all internal state variables, including I/O streams, SSE management, tools registry, and ID counters, to their default empty or uninitialized states.

**Parameters:**
- `config` — The configuration settings for the MCP server connection.
- `event_bus` — An optional shared reference to an application event bus for communication.

**Example:**
```rs
let client = Client::new(server_config, Some(event_bus));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [next_id](next_id.md)
- [server_info](server_info.md)
- [JsonRpcRequest](JsonRpcRequest.md)
- [JsonRpcNotification](JsonRpcNotification.md)
- [JsonRpcResponse](JsonRpcResponse.md)
- [JsonRpcError](JsonRpcError.md)
- [MCPClient](MCPClient.md)
- [McpToolInfo](McpToolInfo.md)
<!-- OMEN:SEE_ALSO:END -->
