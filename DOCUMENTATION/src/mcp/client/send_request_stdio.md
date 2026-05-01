## send_request_stdio

**Syntax:**
```rs
async fn send_request_stdio(&self, method: &str, params: Option<serde_json::Value>) -> Result<serde_json::Value, String>
```

**Description:**
Sends a JSON-RPC 2.0 request via standard input to an MCP client process and waits for the response on standard output. It handles serialization, I/O locking, error checking, and deserialization of the result or error.

**Parameters:**
- `method` — The name of the method to call (e.g., "initialize", "ping").
- `params` — An optional JSON value containing the parameters for the request; use `None` if no arguments are required.

**Returns:**
A `Result` containing the response data as a `serde_json::Value` on success, or an error message string if the I/O fails or the server returns a non-null error object.

**Example:**
```rs
// Send a ping request to the MCP client
let result: serde_json::Value = send_request_stdio("ping", None).await?;
println!("Server responded with: {}", result);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [JsonRpcRequest](JsonRpcRequest.md)
- [JsonRpcResponse](JsonRpcResponse.md)
- [new](new.md)
- [next_id](next_id.md)
- [JsonRpcNotification](JsonRpcNotification.md)
- [JsonRpcError](JsonRpcError.md)
- [MCPClient](MCPClient.md)
- [McpToolInfo](McpToolInfo.md)
<!-- OMEN:SEE_ALSO:END -->
