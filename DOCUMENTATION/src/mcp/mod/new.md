## new

**Syntax:**
```rs
pub fn new(event_bus: Arc<EventBus>) -> Self
```

**Description:**
Creates a new instance of the MCP server manager with initialized collections and a provided event bus.

**Parameters:**
- `event_bus` — The shared `Arc<EventBus>` used for inter-component communication.

**Returns:**
A new `Self` (the main struct) with an empty servers map, a pending tool registry, and an empty UI cache.

**Example:**
```rs
let manager = Mgr::new(Arc::new(EventBus::new()));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpServerStatus](McpServerStatus.md)
- [McpServerState](McpServerState.md)
- [MCPClientManager](MCPClientManager.md)
- [get_ui_states_sync](get_ui_states_sync.md)
- [set_registry](set_registry.md)
- [refresh_registry](refresh_registry.md)
- [load_from_config](load_from_config.md)
- [connect_server](connect_server.md)
<!-- OMEN:SEE_ALSO:END -->
