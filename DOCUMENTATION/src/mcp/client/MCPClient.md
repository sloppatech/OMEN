## MCPClient

**Syntax:**
```rs
pub struct MCPClient {
    config: McpServerConfig,
    stdin: Arc<Mutex<Option<tokio::process::ChildStdin>>>,
    stdout: Arc<Mutex<Option<BufReader<tokio::process::ChildStdout>>>>,
    sse_endpoint: Arc<Mutex<Option<String>>>,
    sse_pending: PendingMap,
    sse_shutdown: Arc<Mutex<Option<tokio::sync::watch::Sender<bool>>>>,
    server_info: Arc<Mutex<Option<String>>>,
    tools: Arc<Mutex<Vec<McpToolInfo>>>,
    event_bus: Option<Arc<EventBus>>,
    next_id: Arc<std::sync::atomic::AtomicU64>,
}
```

**Description:**
Represents the core state and runtime resources for a Model Context Protocol (MCP) client, managing both Stdio and SSE transport mechanisms. It holds configuration, I/O handles, tool metadata, and synchronization primitives required to maintain the connection lifecycle.

**Parameters:**
None (Struct definition).

**Example:**
```rs
// Minimal conceptual usage example
let client = MCPClient {
    config: get_config(),
    stdin: Arc::new(Mutex::new(None)),
    stdout: Arc::new(Mutex::new(None)),
    sse_endpoint: Arc::new(Mutex::new(None)),
    sse_pending: PendingMap::new(),
    sse_shutdown: Arc::new(Mutex::new(None)),
    server_info: Arc::new(Mutex::new(None)),
    tools: Arc::new(Mutex::new(Vec::new())),
    event_bus: Some(event_bus.clone()),
    next_id: Arc::new(AtomicU64::new(1)),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpToolInfo](McpToolInfo.md)
- [next_id](next_id.md)
- [server_info](server_info.md)
- [JsonRpcRequest](JsonRpcRequest.md)
- [JsonRpcNotification](JsonRpcNotification.md)
- [JsonRpcResponse](JsonRpcResponse.md)
- [JsonRpcError](JsonRpcError.md)
- [new](new.md)
<!-- OMEN:SEE_ALSO:END -->
