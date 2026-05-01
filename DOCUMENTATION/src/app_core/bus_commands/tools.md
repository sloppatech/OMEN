## tools

**Syntax:**
```rs
pub fn tools(&self) -> Arc<ToolRegistry>;
```

**Description:**
Returns a shared reference to the internal `ToolRegistry` instance, allowing access to registered tools without transferring ownership.

**Parameters:**
None

**Returns:**
An `Arc<ToolRegistry>` containing a thread-safe reference to the tool registry.

**Example:**
```rs
// Accessing the registry in another part of the application
let registry = app_core.tools();
if let Some(tool) = registry.get("my_tool") {
    // Use the tool...
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CommandBus](CommandBus.md)
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
- [set_session](set_session.md)
- [set_llm_model](set_llm_model.md)
<!-- OMEN:SEE_ALSO:END -->
