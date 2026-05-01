## get_ui_states_sync

**Syntax:**  
```rs
pub fn get_ui_states_sync(&self) -> Vec<(String, McpServerStatus, Vec<String>)> {
    self.ui_cache.lock().clone()
}
```

**Description:**  
Returns a thread-safe snapshot of the current UI states cache without modifying the original data.

**Returns:**  
A vector of tuples containing:  
- UI state identifier (`String`)  
- Server status (`McpServerStatus`)  
- Associated configuration items (`Vec<String>`)  

**Example:**  
```rs
let server = McpServer::new();
let states = server.get_ui_states_sync();
// Each element in 'states' is (id, status, details) tuple
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpServerStatus](McpServerStatus.md)
- [McpServerState](McpServerState.md)
- [MCPClientManager](MCPClientManager.md)
- [new](new.md)
- [set_registry](set_registry.md)
- [refresh_registry](refresh_registry.md)
- [load_from_config](load_from_config.md)
- [connect_server](connect_server.md)
<!-- OMEN:SEE_ALSO:END -->
