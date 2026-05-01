## refresh_registry

**Syntax:**
```rs
pub async fn refresh_registry(&self)
```

**Description:**
Asynchronously updates the internal tool registry with newly fetched MCP tools and synchronizes the UI cache with current server states. This ensures both backend logic and frontend views reflect the latest system configuration.

**Parameters:**
- None

**Returns:**
None (This is a void asynchronous method).

**Example:**
```rs
// Triggering a full refresh of registry and UI state
my_instance.refresh_registry().await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [get_all_server_states](get_all_server_states.md)
- [get_mcp_tools](get_mcp_tools.md)
- [McpServerStatus](McpServerStatus.md)
- [McpServerState](McpServerState.md)
- [MCPClientManager](MCPClientManager.md)
- [new](new.md)
- [get_ui_states_sync](get_ui_states_sync.md)
- [set_registry](set_registry.md)
<!-- OMEN:SEE_ALSO:END -->
