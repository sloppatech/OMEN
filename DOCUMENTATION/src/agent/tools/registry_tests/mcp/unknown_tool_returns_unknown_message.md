## unknown_tool_returns_unknown_message

**Syntax:**
```rs
async fn unknown_tool_returns_unknown_message();
```

**Description:**
Verifies that the `ToolRegistry` correctly returns an error message indicating an "Unknown tool" when a request is made for a tool name that has not been registered. This test ensures proper handling of invalid tool invocations without crashing or executing undefined behavior.

**Parameters:**
- None (This is a unit test function).

**Returns:**
None (Assertion failures will cause the test to fail).

**Example:**
```rs
// Minimal usage context: This function is part of the mcp.rs registry_tests module.
// It is invoked automatically by the test runner to validate error handling logic.
#[cfg(test)]
mod registry_tests {
    // ... setup code ...
    
    #[tokio::test]
    async fn unknown_tool_returns_unknown_message(); 
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [DummyTool](DummyTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [mcp_tools_are_included_in_get_schemas](mcp_tools_are_included_in_get_schemas.md)
- [mcp_tools_are_callable_via_registry_call](mcp_tools_are_callable_via_registry_call.md)
<!-- OMEN:SEE_ALSO:END -->
