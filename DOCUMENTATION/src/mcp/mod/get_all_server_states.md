## get_all_server_states

**Syntax:**
```rs
pub async fn get_all_server_states(&self) -> Vec<(String, McpServerStatus, Vec<String>)>
```

**Description:**
Asynchronously retrieves the current state of all registered servers along with their associated tool lists. It iterates through the internal server map, locking access to ensure thread-safe data retrieval.

**Parameters:**
- None (Method takes `self` as an implicit receiver).

**Returns:**
A vector of tuples containing the server name (`String`), its current status (`McpServerStatus`), and a list of available tool names (`Vec<String>`). If a server has no active client connection, the tools list will be empty.

**Example:**
```rs
// Retrieve states for all servers in the manager
let states = manager.get_all_server_states().await;

for (name, status, tools) in states {
    println!("Server: {}, Status: {:?}, Tools: {:?}", name, status, tools);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpServerStatus](McpServerStatus.md)
- [new](new.md)
- [McpServerState](McpServerState.md)
- [MCPClientManager](MCPClientManager.md)
- [get_ui_states_sync](get_ui_states_sync.md)
- [set_registry](set_registry.md)
- [refresh_registry](refresh_registry.md)
- [load_from_config](load_from_config.md)
<!-- OMEN:SEE_ALSO:END -->
