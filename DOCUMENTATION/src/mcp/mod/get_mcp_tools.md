## get_mcp_tools

**Syntax:**
```rs
pub async fn get_mcp_tools(&self) -> Vec<std::sync::Arc<dyn crate::agent::tools::Tool>>
```

**Description:**
Retrieves and aggregates all MCP (Model Context Protocol) tools from connected servers. Iterates through registered server states, checking connectivity before collecting available tools.

**Parameters:**
- None — operates on self instance only

**Returns:**
A vector of Arc-wrapped Tool trait objects representing all available MCP tools from connected servers. Empty if no servers are connected or available.

**Example:**
```rs
// Collect all available MCP tools
let tools = agent.get_mcp_tools().await;

// Use each tool's capabilities
for tool in tools {
    println!("Tool: {}", tool.name());
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [McpServerStatus](McpServerStatus.md)
- [McpServerState](McpServerState.md)
- [MCPClientManager](MCPClientManager.md)
- [get_ui_states_sync](get_ui_states_sync.md)
- [set_registry](set_registry.md)
- [refresh_registry](refresh_registry.md)
- [load_from_config](load_from_config.md)
<!-- OMEN:SEE_ALSO:END -->
