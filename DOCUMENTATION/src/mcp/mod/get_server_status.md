## get_server_status

**Syntax:**
```rs
pub async fn get_server_status(&self, name: &str) -> McpServerStatus
```

**Description:**  
Retrieves the current status of a named MCP server from the internal registry.

**Parameters:**
- `name` — The identifier of the server to query.

**Returns:**
The server's current operational status (e.g., Connected, Disconnected), or Disconnected if no such server exists.

**Example:**
```rs
let status = get_server_status("my_server").await;
if status == McpServerStatus::Disconnected { /* handle */ }
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpServerStatus](McpServerStatus.md)
- [McpServerState](McpServerState.md)
- [MCPClientManager](MCPClientManager.md)
- [new](new.md)
- [get_ui_states_sync](get_ui_states_sync.md)
- [set_registry](set_registry.md)
- [refresh_registry](refresh_registry.md)
- [load_from_config](load_from_config.md)
<!-- OMEN:SEE_ALSO:END -->
