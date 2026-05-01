## call_tool

**Syntax:**
```rs
pub async fn call_tool(&self, name: &str, args: serde_json::Value) -> Result<serde_json::Value, String>
```

**Description:**  
Sends a request to execute an MCP tool with the specified name and arguments.

**Parameters:**
- `name` — The identifier of the tool to invoke.
- `args` — A JSON object containing input parameters for the tool execution.

**Returns:**  
The result of the tool invocation as a JSON value or an error message on failure.

**Example:**
```rs
let response = client.call_tool("calculator", serde_json::json!({"a": 5, "b": 3})).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [send_request](send_request.md)
- [JsonRpcRequest](JsonRpcRequest.md)
- [JsonRpcNotification](JsonRpcNotification.md)
- [JsonRpcResponse](JsonRpcResponse.md)
- [JsonRpcError](JsonRpcError.md)
- [MCPClient](MCPClient.md)
- [McpToolInfo](McpToolInfo.md)
<!-- OMEN:SEE_ALSO:END -->
