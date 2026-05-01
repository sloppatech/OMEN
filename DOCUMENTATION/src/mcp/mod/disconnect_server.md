## disconnect_server

**Syntax:**
```rs
pub async fn disconnect_server(&self, name: &str)
```

**Description:**
Asynchronously terminates the connection to a named MCP server and updates its status. It ensures the client state is cleared and triggers a registry refresh upon completion.

**Parameters:**
- `name` — The identifier of the server to disconnect.

**Example:**
```rs
// Disconnect the "production" server
server.disconnect_server("production").await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpServerStatus](McpServerStatus.md)
- [refresh_registry](refresh_registry.md)
- [McpServerState](McpServerState.md)
- [MCPClientManager](MCPClientManager.md)
- [new](new.md)
- [get_ui_states_sync](get_ui_states_sync.md)
- [set_registry](set_registry.md)
- [load_from_config](load_from_config.md)
<!-- OMEN:SEE_ALSO:END -->
