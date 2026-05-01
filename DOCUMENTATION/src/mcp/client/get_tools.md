## get_tools

**Syntax:**
```rs
pub async fn get_tools(&self) -> Vec<McpToolInfo>
```

**Description:**
Retrieves a thread-safe snapshot of all available tools from the MCP client instance. It asynchronously locks internal state to ensure consistency before returning the list.

**Returns:**
A `Vec` containing `McpToolInfo` structures representing each registered tool's metadata and capabilities.

**Example:**
```rs
let tools = client.get_tools().await;
for tool in tools {
    println!("Tool: {}", tool.name);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpToolInfo](McpToolInfo.md)
- [JsonRpcRequest](JsonRpcRequest.md)
- [JsonRpcNotification](JsonRpcNotification.md)
- [JsonRpcResponse](JsonRpcResponse.md)
- [JsonRpcError](JsonRpcError.md)
- [MCPClient](MCPClient.md)
- [new](new.md)
- [name](name.md)
<!-- OMEN:SEE_ALSO:END -->
