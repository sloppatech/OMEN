## set_mcp_tools

**Syntax:**  
```rs
pub fn set_mcp_tools(&self, tools: Vec<Arc<dyn Tool>>)
```

**Description:**  
Sets the registered Model Context Protocol (MCP) tools for the agent by updating the internal MCP registry.

**Parameters:**  
- `tools` — A vector of trait objects (`dyn Tool`) wrapped in atomic reference-counted pointers to be registered with the MCP system.

**Example:**  
```rs
agent.set_mcp_tools(vec![Arc::new(MyCustomTool {})]);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ToolRegistry](ToolRegistry.md)
- [new](new.md)
- [current_mcp_version](current_mcp_version.md)
- [mcp_descriptions](mcp_descriptions.md)
- [call](call.md)
- [get_schemas](get_schemas.md)
<!-- OMEN:SEE_ALSO:END -->
