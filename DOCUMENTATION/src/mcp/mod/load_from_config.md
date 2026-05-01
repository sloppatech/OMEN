## load_from_config

**Syntax:**
```rs
pub async fn load_from_config(self: &Arc<Self>, configs: Vec<McpServerConfig>)
```

**Description:**
Asynchronously initializes and attempts to connect MCP servers based on a provided list of configurations. It updates the internal server registry, spawning background tasks for each enabled server to handle connection logic asynchronously.

**Parameters:**
- `configs` — A vector of `McpServerConfig` structs defining the properties (name, host, etc.) and enabled status for each MCP server.

**Example:**
```rs
// Assuming 'manager' is an Arc<Manager>:
let configs = vec![
    McpServerConfig { name: "server1".into(), enabled: true, ..Default::default() },
    McpServerConfig { name: "server2".into(), enabled: false, ..Default::default() },
];

manager.load_from_config(configs).await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpServerStatus](McpServerStatus.md)
- [McpServerState](McpServerState.md)
- [new](new.md)
- [refresh_registry](refresh_registry.md)
- [MCPClientManager](MCPClientManager.md)
- [get_ui_states_sync](get_ui_states_sync.md)
- [set_registry](set_registry.md)
- [connect_server](connect_server.md)
<!-- OMEN:SEE_ALSO:END -->
