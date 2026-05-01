## mcp_tools_are_included_in_get_schemas

**Syntax:**
```rs
fn mcp_tools_are_included_in_get_schemas();
```

**Description:**
Verifies that tools registered via `set_mcp_tools` are correctly included in the JSON schemas returned by `get_schemas`. This test ensures that MCP (Model Context Protocol) tools are properly serialized with their expected metadata, such as the function name.

**Parameters:**
None

**Example:**
```rs
// Minimal usage example illustrating the context of this test function:
let reg = ToolRegistry::new(/* ... */);
reg.set_mcp_tools(vec![Arc::new(DummyTool)]);
let schemas = reg.get_schemas();
assert!(schemas.iter().any(|s| {
    s.get("function")
        .and_then(|f| f.get("name"))
        .map_or(false, |n| n.as_str() == Some("dummy_mcp"))
}));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DummyTool](DummyTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [mcp_tools_are_callable_via_registry_call](mcp_tools_are_callable_via_registry_call.md)
- [unknown_tool_returns_unknown_message](unknown_tool_returns_unknown_message.md)
<!-- OMEN:SEE_ALSO:END -->
