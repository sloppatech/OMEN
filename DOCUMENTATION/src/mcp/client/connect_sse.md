## connect_sse

**Syntax:**
```rs
async fn connect_sse(&self) -> Result<(), String>
```

**Description:**
Establishes a Server-Sent Events (SSE) connection to the configured MCP server URL. It spawns a background task to parse incoming event streams, extract the endpoint URL, and resolve pending JSON-RPC requests or responses.

**Parameters:**
- `self` — The client instance containing configuration such as the base URL, server name, and host header.

**Returns:**
- `Ok(())` — Connection established successfully and the endpoint URL has been extracted.
- `Err(String)` — Failure to connect due to network errors, missing configuration (URL), or premature termination of the reader task.

**Example:**
```rs
// Establishes an SSE connection, blocking until the server responds with an 'endpoint' event.
client.connect_sse().await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [JsonRpcResponse](JsonRpcResponse.md)
- [new](new.md)
- [name](name.md)
- [JsonRpcRequest](JsonRpcRequest.md)
- [JsonRpcNotification](JsonRpcNotification.md)
- [JsonRpcError](JsonRpcError.md)
- [MCPClient](MCPClient.md)
- [McpToolInfo](McpToolInfo.md)
<!-- OMEN:SEE_ALSO:END -->
