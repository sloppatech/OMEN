## send_notification_sse

**Syntax:**
```rs
async fn send_notification_sse(&self, method: &str) -> Result<(), String>
```

**Description:**
Sends an SSE notification to the configured endpoint using a POST request with JSON-RPC 2.0 format. It retrieves the SSE endpoint from a thread-safe lock and returns an error if the endpoint is not yet ready or if the HTTP request fails.

**Parameters:**
- `method` — The name of the method being notified (e.g., "notifications/update").

**Returns:**
`Ok(())` on success; `Err(String)` containing a description of why the operation failed (either missing endpoint or network error).

**Example:**
```rs
// Usage within an async context
match client.send_notification_sse("notifications/message").await {
    Ok(_) => println!("Notification sent successfully"),
    Err(e) => eprintln!("Failed to send notification: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [JsonRpcNotification](JsonRpcNotification.md)
- [new](new.md)
- [sse_host_header](sse_host_header.md)
- [JsonRpcRequest](JsonRpcRequest.md)
- [JsonRpcResponse](JsonRpcResponse.md)
- [JsonRpcError](JsonRpcError.md)
- [MCPClient](MCPClient.md)
- [McpToolInfo](McpToolInfo.md)
<!-- OMEN:SEE_ALSO:END -->
