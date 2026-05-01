## send_notification_stdio

**Syntax:**
```rs
async fn send_notification_stdio(&self, method: &str) -> Result<(), String>
```

**Description:**
Constructs a JSON-RPC 2.0 notification and writes it to the standard input stream for transport to the MCP server.

**Parameters:**
- `method` — The name of the RPC method (e.g., "initialized") associated with this notification.

**Returns:**
- Returns `Ok(())` on successful transmission, or an error string describing serialization or I/O failures.

**Example:**
```rs
// Send a standard initialization completion notification
client.send_notification_stdio("initialized").await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [JsonRpcNotification](JsonRpcNotification.md)
- [JsonRpcRequest](JsonRpcRequest.md)
- [JsonRpcResponse](JsonRpcResponse.md)
- [JsonRpcError](JsonRpcError.md)
- [MCPClient](MCPClient.md)
- [McpToolInfo](McpToolInfo.md)
- [new](new.md)
- [name](name.md)
<!-- OMEN:SEE_ALSO:END -->
