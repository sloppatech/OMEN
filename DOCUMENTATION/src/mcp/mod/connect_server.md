## connect_server

**Syntax:**
```rs
pub async fn connect_server(&self, name: &str) -> Result<(), String>
```

**Description:**
Establishes a connection to an MCP server identified by the provided `name`. It initializes the client, updates the server status to `Connecting`, and attempts the actual handshake. Upon success, it refreshes the registry; on failure, it logs the error state in the server list.

**Parameters:**
- `name` — The unique identifier of the MCP server to connect to.

**Returns:**
- `Ok(())` if the connection was established successfully and the registry updated.
- `Err(String)` containing an error message if the server name is unknown or the connection attempt fails.

**Example:**
```rs
// Attempt to connect to a configured server named "github"
let result = manager.connect_server("github").await;
match result {
    Ok(_) => println!("Server connected successfully"),
    Err(e) => eprintln!("Connection failed: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpServerStatus](McpServerStatus.md)
- [new](new.md)
- [refresh_registry](refresh_registry.md)
- [McpServerState](McpServerState.md)
- [MCPClientManager](MCPClientManager.md)
- [get_ui_states_sync](get_ui_states_sync.md)
- [set_registry](set_registry.md)
- [load_from_config](load_from_config.md)
<!-- OMEN:SEE_ALSO:END -->
