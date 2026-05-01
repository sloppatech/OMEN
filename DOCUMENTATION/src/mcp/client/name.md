## name

**Syntax:**
```rs
pub fn name(&self) -> &str
```

**Description:**
Returns the configuration name associated with this client instance as a string slice.

**Parameters:**
None

**Example:**
```rs
let config_name = client.name();
println!("Client configured for: {}", config_name);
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
- [next_id](next_id.md)
<!-- OMEN:SEE_ALSO:END -->
