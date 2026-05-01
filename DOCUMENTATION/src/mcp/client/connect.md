## connect

**Syntax:**
```rs
pub async fn connect(&self) -> Result<(), String>
```

**Description:**
Establishes an MCP connection via the configured transport, performs initialization handshake, and discovers available server tools.

**Returns:**
Returns `Ok(())` on successful connection; otherwise returns a descriptive error string if the handshake or tool discovery fails.

**Example:**
```rs
// Initialize and connect to the MCP server
if let Err(e) = client.connect().await {
    println!("Connection failed: {}", e);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpToolInfo](McpToolInfo.md)
- [new](new.md)
- [name](name.md)
- [send_request](send_request.md)
- [send_notification](send_notification.md)
- [connect_stdio](connect_stdio.md)
- [connect_sse](connect_sse.md)
- [server_info](server_info.md)
<!-- OMEN:SEE_ALSO:END -->
