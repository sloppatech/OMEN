## JsonRpcError

**Syntax:**
```rs
pub struct JsonRpcError {
    pub code: i64,
    pub message: String,
}
```

**Description:**
Represents a standard JSON-RPC error response containing an error code and a descriptive message string. It is used to signal protocol violations or internal failures within the MCP client implementation.

**Parameters:**
- `code` — An integer representing the standardized error code (e.g., -32700 for parse errors).
- `message` — A human-readable string explaining the specific cause of the error.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [JsonRpcRequest](JsonRpcRequest.md)
- [JsonRpcNotification](JsonRpcNotification.md)
- [JsonRpcResponse](JsonRpcResponse.md)
- [MCPClient](MCPClient.md)
- [McpToolInfo](McpToolInfo.md)
- [new](new.md)
- [name](name.md)
- [next_id](next_id.md)
<!-- OMEN:SEE_ALSO:END -->
