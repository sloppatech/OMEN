## mcp_tools_are_callable_via_registry_call

**Syntax:**
```rs
async fn mcp_tools_are_callable_via_registry_call()
```

**Description:**
Verifies that tools registered as MCP (Model Context Protocol) tools can be successfully invoked through the `ToolRegistry::call` method. The test initializes a registry, registers a dummy tool, and asserts that calling it returns "ok".

**Parameters:**
None (Unit test function).

**Example:**
```rs
// Minimal usage concept from the test:
let reg = ToolRegistry::new(...);
reg.set_mcp_tools(vec![Arc::new(DummyTool)]);
let result = reg.call(
    ToolCall { name: "dummy_mcp", arguments: json!({}), id: "tc" },
    &security_config,
    &config
).await;
assert_eq!(result.out, "ok");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DummyTool](DummyTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [mcp_tools_are_included_in_get_schemas](mcp_tools_are_included_in_get_schemas.md)
- [unknown_tool_returns_unknown_message](unknown_tool_returns_unknown_message.md)
<!-- OMEN:SEE_ALSO:END -->
