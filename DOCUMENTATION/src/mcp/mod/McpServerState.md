## McpServerState

**Syntax:**
```rs
pub struct McpServerState {
    pub config: McpServerConfig,
    pub client: Option<Arc<MCPClient>>,
    pub status: McpServerStatus,
}
```

**Description:**
Represents the runtime state of an MCP server instance, encapsulating its configuration, optional active client connection, and current operational status.

**Parameters:**
- `config` — The server's configuration settings (`McpServerConfig`).
- `client` — An optional shared reference to the connected MCP client (`Option<Arc<MCPClient>>`).
- `status` — The current operational state of the server (`McpServerStatus`).

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpServerStatus](McpServerStatus.md)
- [MCPClientManager](MCPClientManager.md)
- [new](new.md)
- [get_ui_states_sync](get_ui_states_sync.md)
- [set_registry](set_registry.md)
- [refresh_registry](refresh_registry.md)
- [load_from_config](load_from_config.md)
- [connect_server](connect_server.md)
<!-- OMEN:SEE_ALSO:END -->
