## send_request

**Syntax:**
```rs
async fn send_request(&self, method: &str, params: Option<serde_json::Value>) -> Result<serde_json::Value, String>
```

**Description:**
Dispatches an MCP request to the configured transport endpoint (stdio or SSE) and awaits the result. It routes the call internally based on `self.config.transport` and returns either the response JSON or a string error message.

**Parameters:**
- `method` — The name of the method to invoke (e.g., "initialize", "complete").
- `params` — Optional JSON value containing parameters for the request; use `None` if no arguments are required.

**Returns:**
A `Result` containing:
- On success (`Ok`): A `serde_json::Value` representing the response payload from the server.
- On failure (`Err`): A `String` describing the error encountered during transmission or parsing.

**Example:**
```rs
// Assuming 'client' is a valid instance of the MCP client
let response: serde_json::Value = match client.send_request("initialize", None).await {
    Ok(data) => data,
    Err(e) => panic!("Request failed: {}", e),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [send_request_stdio](send_request_stdio.md)
- [send_request_sse](send_request_sse.md)
- [JsonRpcRequest](JsonRpcRequest.md)
- [JsonRpcNotification](JsonRpcNotification.md)
- [JsonRpcResponse](JsonRpcResponse.md)
- [JsonRpcError](JsonRpcError.md)
- [MCPClient](MCPClient.md)
- [McpToolInfo](McpToolInfo.md)
<!-- OMEN:SEE_ALSO:END -->
