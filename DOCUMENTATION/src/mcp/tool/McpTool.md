## McpTool

**Syntax:**
```rs
pub struct McpTool {
    pub server_name: String,
    pub mcp_tool: McpToolInfo,
    pub client: Arc<MCPClient>,
}
```

**Description:**
Represents a registered tool instance, encapsulating the associated server name, the tool's metadata definition, and the shared reference to the MCP client used for execution.

**Parameters:**
- `server_name` — The identifier of the MCP server providing this tool.
- `mcp_tool` — The core tool information (name, description, input schema) as defined by the protocol.
- `client` — A thread-safe shared handle (`Arc<MCPClient>`) to communicate with the MCP server.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [qualified_name](qualified_name.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
