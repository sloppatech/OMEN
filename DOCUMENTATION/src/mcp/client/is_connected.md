## is_connected

**Syntax:**
```rs
pub async fn is_connected(&self) -> bool
```

**Description:**
Checks if the client is currently connected by verifying the existence of active transport resources. The method returns true only when the underlying stdin or SSE endpoint lock contains a value.

**Parameters:**
- None

**Returns:**
`true` if the transport resource (stdin for Stdio, endpoint for SSE) exists; `false` otherwise.

**Example:**
```rs
if client.is_connected().await {
    println!("Transport is active");
} else {
    eprintln!("Not connected");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [JsonRpcRequest](JsonRpcRequest.md)
- [JsonRpcNotification](JsonRpcNotification.md)
- [JsonRpcResponse](JsonRpcResponse.md)
- [JsonRpcError](JsonRpcError.md)
- [MCPClient](MCPClient.md)
- [McpToolInfo](McpToolInfo.md)
- [new](new.md)
- [name](name.md)
<!-- OMEN:SEE_ALSO:END -->
