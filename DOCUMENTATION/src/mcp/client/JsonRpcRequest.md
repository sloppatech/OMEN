## JsonRpcRequest

**Syntax:**
```rs
pub struct JsonRpcRequest {
    pub jsonrpc: String,
    pub id: u64,
    pub method: String,
    pub params: Option<serde_json::Value>,
}
```

**Description:**
Represents a JSON-RPC 2.0 request message containing the protocol version, unique identifier, target method, and optional parameters. Used by the MCP client to initiate remote procedure calls.

**Parameters:**
- `jsonrpc` — The JSON-RPC version string (typically "2.0").
- `id` — A unique integer or string identifier used to match responses to requests.
- `method` — The name of the method to invoke on the server.
- `params` — Optional arguments for the method; omitted during serialization if `None`.

**Example:**
```rs
// Creating a request with parameters
let req = JsonRpcRequest {
    jsonrpc: "2.0".to_string(),
    id: 1,
    method: "initialize".to_string(),
    params: Some(serde_json::json!({
        "protocolVersion": "2024-03-01",
        "capabilities": {}
    })),
};

// Creating a request without parameters (params will be skipped)
let req_simple = JsonRpcRequest {
    jsonrpc: "2.0".to_string(),
    id: 2,
    method: "ping".to_string(),
    params: None,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [JsonRpcNotification](JsonRpcNotification.md)
- [JsonRpcResponse](JsonRpcResponse.md)
- [JsonRpcError](JsonRpcError.md)
- [MCPClient](MCPClient.md)
- [McpToolInfo](McpToolInfo.md)
- [new](new.md)
- [name](name.md)
- [next_id](next_id.md)
<!-- OMEN:SEE_ALSO:END -->
