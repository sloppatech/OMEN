## send_notification

**Syntax:**
```rs
async fn send_notification(&self, method: &str) -> Result<(), String>
```

**Description:**
Dispatches an MCP notification to the configured transport mechanism (Stdio or SSE). It wraps the underlying transport-specific logic and returns a result indicating success or failure.

**Parameters:**
- `method` — The name of the notification method to be sent.

**Returns:**
- `Ok(())` if the notification was successfully queued for transmission.
- `Err(String)` containing an error message if the operation fails.

**Example:**
```rs
// Sending a standard MCP initialization notification
let result = client.send_notification("initialized").await;
if let Err(err) = result {
    eprintln!("Failed to send notification: {}", err);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [send_notification_stdio](send_notification_stdio.md)
- [send_notification_sse](send_notification_sse.md)
- [JsonRpcRequest](JsonRpcRequest.md)
- [JsonRpcNotification](JsonRpcNotification.md)
- [JsonRpcResponse](JsonRpcResponse.md)
- [JsonRpcError](JsonRpcError.md)
- [MCPClient](MCPClient.md)
- [McpToolInfo](McpToolInfo.md)
<!-- OMEN:SEE_ALSO:END -->
