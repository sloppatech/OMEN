## name

**Syntax:**
```rs
fn name(&self) -> &str
```

**Description:**
Returns the identifier string for this mock tool used within registry tests.

**Returns:**
A static reference to the literal string `"dummy_mcp"`.

**Example:**
```rs
assert_eq!(tool.name(), "dummy_mcp");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DummyTool](DummyTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [mcp_tools_are_included_in_get_schemas](mcp_tools_are_included_in_get_schemas.md)
- [mcp_tools_are_callable_via_registry_call](mcp_tools_are_callable_via_registry_call.md)
- [unknown_tool_returns_unknown_message](unknown_tool_returns_unknown_message.md)
<!-- OMEN:SEE_ALSO:END -->
