## next_id

**Syntax:**
```rs
fn next_id(&self) -> u64
```

**Description:**
Atomically increments the internal counter and returns the current value to ensure thread-safe unique identifiers.

**Returns:**
The next sequential 64-bit unsigned integer representing a unique ID.

**Example:**
```rs
let id = client.next_id();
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
