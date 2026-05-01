## mcp_descriptions

**Syntax:**
```rs
pub fn mcp_descriptions(&self) -> String
```

**Description:**
Returns a concatenated string of descriptions for all configured MCP (Model Context Protocol) servers. This function acts as a wrapper that retrieves the aggregated descriptions from the internal `mcp` module and the current agent's configuration.

**Parameters:**
None.

**Returns:**
A single `String` containing the combined descriptions of available tools and capabilities across all registered MCP servers.

**Example:**
```rs
let agent = Agent::new();
let desc_str = agent.mcp_descriptions();
println!("Available capabilities:\n{}", desc_str);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ToolRegistry](ToolRegistry.md)
- [new](new.md)
- [set_mcp_tools](set_mcp_tools.md)
- [current_mcp_version](current_mcp_version.md)
- [call](call.md)
- [get_schemas](get_schemas.md)
<!-- OMEN:SEE_ALSO:END -->
