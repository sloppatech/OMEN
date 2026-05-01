[PROMPT INJECTION WARNING] Pattern detected: system_prompt



## ToolRegistry

**Syntax:**
```rs
pub struct ToolRegistry {
    pub tools: Vec<Box<dyn Tool>>,
    pub cached_descriptions: String,
    pub read_tracker: Arc<parking_lot::Mutex<ReadTracker>>,
    pub mcp: crate::agent::tool_mcp_catalog::McpToolCatalog,
}
```

**Description:**
Represents a registry of available tools within the agent system, storing tool instances, pre-computed descriptions for system prompts, and access to external MCP (Model Context Protocol) catalogs. It provides thread-safe tracking of tool usage via an internal mutex-protected read tracker.

**Parameters:**
- `tools` — A vector of boxed trait objects representing individual registered tools.
- `cached_descriptions` — A string containing pre-serialized descriptions optimized for system prompt inclusion, computed once during construction.
- `read_tracker` — An atomic reference-counted pointer to a mutex-wrapped tracker used to monitor and record tool read operations safely across threads.
- `mcp` — The module-specific catalog instance managing external tools available via the Model Context Protocol.

**Returns:**
N/A (Constructor)

**Example:**
```rs
let registry = ToolRegistry {
    tools: vec![Box::new(MyCustomTool)],
    cached_descriptions: "My Custom Tool: does X.".to_string(),
    read_tracker: Arc::new(parking_lot::Mutex::new(ReadTracker::default())),
    mcp: McpToolCatalog::new()?,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [set_mcp_tools](set_mcp_tools.md)
- [current_mcp_version](current_mcp_version.md)
- [mcp_descriptions](mcp_descriptions.md)
- [call](call.md)
- [get_schemas](get_schemas.md)
<!-- OMEN:SEE_ALSO:END -->
