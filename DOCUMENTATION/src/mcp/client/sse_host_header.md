## sse_host_header

**Syntax:**
```rs
fn sse_host_header(&self) -> Option<String>
```

**Description:**
Retrieves the configured host header value used for Server-Sent Events (SSE).

**Returns:**
The host string wrapped in `Some`, or `None` if no host header is configured.

**Example:**
```rs
// Check for a custom host header before sending requests
if let Some(host) = client.sse_host_header() {
    println!("Host header: {}", host);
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
