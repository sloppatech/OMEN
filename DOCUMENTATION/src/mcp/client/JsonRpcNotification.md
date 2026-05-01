## JsonRpcNotification

**Syntax:**
```rs
pub struct JsonRpcNotification {
    pub jsonrpc: String,
    pub method: String,
    pub params: Option<serde_json::Value>,
}
```

**Description:**
Represents a JSON-RPC notification message used to send requests that do not expect a response. The `params` field is optional and omitted during serialization if it contains no data.

**Parameters:**
- `jsonrpc` — Specifies the protocol version string (e.g., "2.0").
- `method` — Identifies the name of the method to be executed.
- `params` — Contains an array or object of parameters for the method call; may be absent if no arguments are required.

**Example:**
```rs
// Create a notification without parameters
let notif = JsonRpcNotification {
    jsonrpc: "2.0".to_string(),
    method: "notifications/initialized".to_string(),
    params: None,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [JsonRpcRequest](JsonRpcRequest.md)
- [JsonRpcResponse](JsonRpcResponse.md)
- [JsonRpcError](JsonRpcError.md)
- [MCPClient](MCPClient.md)
- [McpToolInfo](McpToolInfo.md)
- [new](new.md)
- [name](name.md)
- [next_id](next_id.md)
<!-- OMEN:SEE_ALSO:END -->
