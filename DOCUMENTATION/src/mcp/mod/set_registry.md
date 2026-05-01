## set_registry

**Syntax:**
```rs
pub fn set_registry(&self, registry: Arc<ToolRegistry>);
```

**Description:**
Assigns a new `ToolRegistry` instance to the internal tool registry slot within the lock-protected state. This allows thread-safe updates to the active registry configuration by wrapping it in an `Arc`.

**Parameters:**
- `registry` — The `Arc<ToolRegistry>` containing the tools and logic to be used by the system.

**Returns:**
None (void function).

**Example:**
```rs
let new_registry = Arc::new(ToolRegistry::new());
system.set_registry(new_registry);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpServerStatus](McpServerStatus.md)
- [McpServerState](McpServerState.md)
- [MCPClientManager](MCPClientManager.md)
- [new](new.md)
- [get_ui_states_sync](get_ui_states_sync.md)
- [refresh_registry](refresh_registry.md)
- [load_from_config](load_from_config.md)
- [connect_server](connect_server.md)
<!-- OMEN:SEE_ALSO:END -->
