## MCPClientManager

**Syntax:**
```rs
pub struct MCPClientManager {
    servers: Arc<Mutex<HashMap<String, McpServerState>>>,
    event_bus: Arc<EventBus>,
    tool_registry: parking_lot::Mutex<Option<Arc<ToolRegistry>>>,
    ui_cache: parking_lot::Mutex<Vec<(String, McpServerStatus, Vec<String>)>>,
}
```

**Description:**
Manages the lifecycle of multiple MCP servers and coordinates events and state snapshots for UI consumption. It maintains internal thread-safe registries for active servers, tools, and a cached status view updated by `refresh_registry`.

**Parameters:**
None (Constructor not shown in snippet).

**Returns:**
N/A (Struct definition only).

**Example:**
```rs
// Minimal usage concept: Accessing the event bus or server list
let manager = MCPClientManager::new(); // hypothetical constructor
manager.event_bus.subscribe(|event| { /* handle event */ });
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpServerStatus](McpServerStatus.md)
- [McpServerState](McpServerState.md)
- [new](new.md)
- [get_ui_states_sync](get_ui_states_sync.md)
- [set_registry](set_registry.md)
- [refresh_registry](refresh_registry.md)
- [load_from_config](load_from_config.md)
- [connect_server](connect_server.md)
<!-- OMEN:SEE_ALSO:END -->
