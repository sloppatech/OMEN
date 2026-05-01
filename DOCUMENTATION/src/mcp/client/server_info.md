## server_info

**Syntax:**
```rs
pub fn server_info(&self) -> Option<String>
```

**Description:**  
Retrieves the current server information by attempting a non-blocking lock on internal state; returns `None` if unavailable due to locking contention or missing data.

**Returns:**  
`Some(String)` containing the server details when accessible, otherwise `None`.

**Example:**
```rs
if let Some(info) = client.server_info() {
    println!("Server info: {}", info);
} else {
    eprintln!("No server information available.");
}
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
- [name](name.md)
<!-- OMEN:SEE_ALSO:END -->
