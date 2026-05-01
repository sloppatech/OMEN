## connect_stdio

**Syntax:**
```rs
async fn connect_stdio(&self) -> Result<(), String>
```

**Description:**
Establishes a connection to an MCP server by spawning it as a child process and configuring its standard streams for inter-process communication. The method validates that a command is configured, spawns the process using `tokio::process`, and redirects stdin/stdout into internal locks while optionally streaming stderr logs to the console.

**Parameters:**
None (this is an instance method on `self`).

**Returns:**
`Result<(), String>` — Returns `Ok(())` if the child process spawns successfully and streams are attached; returns a descriptive error string if the command is missing or if spawning fails.

**Example:**
```rs
// Usage within an async context
let result = client.connect_stdio().await;
if let Err(e) = result {
    eprintln!("Failed to start server: {}", e);
} else {
    // Stdin and stdout are now available via internal locks
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [name](name.md)
- [JsonRpcRequest](JsonRpcRequest.md)
- [JsonRpcNotification](JsonRpcNotification.md)
- [JsonRpcResponse](JsonRpcResponse.md)
- [JsonRpcError](JsonRpcError.md)
- [MCPClient](MCPClient.md)
- [McpToolInfo](McpToolInfo.md)
<!-- OMEN:SEE_ALSO:END -->
