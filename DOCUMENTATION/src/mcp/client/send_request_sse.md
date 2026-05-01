## send_request_sse

**Syntax:**
```rs
async fn send_request_sse(&self, method: &str, params: Option<serde_json::Value>) -> Result<serde_json::Value, String>
```

**Description:**
Sends a JSON-RPC 2.0 request over an SSE (Server-Sent Events) POST endpoint and waits for the corresponding response. It manages request IDs internally to correlate the outgoing request with the incoming asynchronous response stream.

**Parameters:**
- `method` — The name of the RPC method to invoke (e.g., "initialize", "complete").
- `params` — Optional JSON parameters associated with the method call; set to `None` if no arguments are required.

**Returns:**
A `Result` containing a parsed `serde_json::Value` on success, or an error string describing connection failures, non-success HTTP status codes, or channel closure issues.

**Example:**
```rs
// Minimal usage example for invoking an RPC method
let response: serde_json::Value = client.send_request_sse("ping", None).await?;
println!("Response ID: {}", response);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [JsonRpcRequest](JsonRpcRequest.md)
- [new](new.md)
- [next_id](next_id.md)
- [sse_host_header](sse_host_header.md)
- [JsonRpcNotification](JsonRpcNotification.md)
- [JsonRpcResponse](JsonRpcResponse.md)
- [JsonRpcError](JsonRpcError.md)
- [MCPClient](MCPClient.md)
<!-- OMEN:SEE_ALSO:END -->
