## DummyTool

**Syntax:**
```rs
struct DummyTool;
```

**Description:**
A zero-sized marker struct used as a placeholder for testing the MCP tool registry within the agent subsystem.

**Example:**
```rs
// Reference the type in test registration logic
let _tool = DummyTool;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [mcp_tools_are_included_in_get_schemas](mcp_tools_are_included_in_get_schemas.md)
- [mcp_tools_are_callable_via_registry_call](mcp_tools_are_callable_via_registry_call.md)
- [unknown_tool_returns_unknown_message](unknown_tool_returns_unknown_message.md)
<!-- OMEN:SEE_ALSO:END -->
