## disconnect

**Syntax:**
```rs
pub async fn disconnect(&self);
```

**Description:**  
Asynchronously terminates all active transport connections (Stdio and SSE) for the MCP client, clears pending events, and publishes a disconnection system event if an event bus is configured.

**Parameters:**
- None

**Example:**
```rs
client.disconnect().await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [JsonRpcRequest](JsonRpcRequest.md)
- [JsonRpcNotification](JsonRpcNotification.md)
- [JsonRpcResponse](JsonRpcResponse.md)
- [JsonRpcError](JsonRpcError.md)
- [MCPClient](MCPClient.md)
- [McpToolInfo](McpToolInfo.md)
- [new](new.md)
<!-- OMEN:SEE_ALSO:END -->
