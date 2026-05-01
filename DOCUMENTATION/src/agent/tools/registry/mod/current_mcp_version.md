## current_mcp_version

**Syntax:**
```rs
pub fn current_mcp_version(&self) -> usize;
```

**Description:**
Returns the current version number of the managed MCP (Model Context Protocol) instance associated with the agent. This function acts as a wrapper that delegates to the underlying `mcp::current_version` implementation.

**Parameters:**
- None

**Returns:**
A `usize` value representing the current semantic version or identifier of the MCP protocol being used.

**Example:**
```rs
let version = agent.current_mcp_version();
println!("MCP is running at version: {}", version);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ToolRegistry](ToolRegistry.md)
- [new](new.md)
- [set_mcp_tools](set_mcp_tools.md)
- [mcp_descriptions](mcp_descriptions.md)
- [call](call.md)
- [get_schemas](get_schemas.md)
<!-- OMEN:SEE_ALSO:END -->
