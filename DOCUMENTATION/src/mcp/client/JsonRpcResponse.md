## JsonRpcResponse

**Syntax:**
```rs
pub struct JsonRpcResponse {
    pub jsonrpc: String,
    pub id: Option<u64>,
    pub result: Option<serde_json::Value>,
    pub error: Option<JsonRpcError>,
}
```

**Description:**
Represents a JSON-RPC 2.0 response object containing the protocol version, request ID, and either a successful result or an error object. The `jsonrpc` field is currently unused in this implementation context but included for structural compliance.

**Parameters:**
- `jsonrpc` — String specifying the JSON-RPC protocol version (e.g., "2.0").
- `id` — Unique identifier of the request being responded to; `None` indicates a notification response.
- `result` — The payload containing the successful result data if no error occurred.
- `error` — The payload containing error details if the request failed, otherwise `None`.

**Returns:**
N/A (This is a struct definition, not a function).

**Example:**
```rs
// Creating a successful response with an ID of 1 and a string result
let resp = JsonRpcResponse {
    jsonrpc: "2.0".to_string(),
    id: Some(1),
    result: Some(serde_json::Value::String("Success".to_string())),
    error: None,
};

// Creating an error response for the same request ID
let err_resp = JsonRpcResponse {
    jsonrpc: "2.0".to_string(),
    id: Some(1),
    result: None,
    error: Some(JsonRpcError { code: -32700, message: "Parse error", data: None }),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [JsonRpcError](JsonRpcError.md)
- [JsonRpcRequest](JsonRpcRequest.md)
- [JsonRpcNotification](JsonRpcNotification.md)
- [MCPClient](MCPClient.md)
- [McpToolInfo](McpToolInfo.md)
- [new](new.md)
- [name](name.md)
- [next_id](next_id.md)
<!-- OMEN:SEE_ALSO:END -->
