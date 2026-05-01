## McpToolInfo

**Syntax:**
```rs
pub struct McpToolInfo {
    pub name: String,
    pub description: Option<String>,
    pub input_schema: Option<serde_json::Value>,
}
```

**Description:**
Represents metadata for an MCP tool including its name, optional description, and JSON schema defining the expected input parameters.

**Parameters:**
- `name` — The unique identifier/name of the tool
- `description` — Optional human-readable explanation of what the tool does
- `input_schema` — Optional JSON Schema object describing the structure of valid input arguments

**Returns:**
Not applicable (this is a struct definition, not a function).

**Example:**
```rs
let tool = McpToolInfo {
    name: "get_weather".to_string(),
    description: Some("Retrieves weather information for a location.".to_string()),
    input_schema: Some(serde_json::json!({
        "type": "object",
        "properties": {"city": {"type": "string"}},
        "required": ["city"]
    })),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [JsonRpcRequest](JsonRpcRequest.md)
- [JsonRpcNotification](JsonRpcNotification.md)
- [JsonRpcResponse](JsonRpcResponse.md)
- [JsonRpcError](JsonRpcError.md)
- [MCPClient](MCPClient.md)
- [new](new.md)
- [next_id](next_id.md)
<!-- OMEN:SEE_ALSO:END -->
