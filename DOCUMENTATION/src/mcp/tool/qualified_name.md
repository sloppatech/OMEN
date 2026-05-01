## MCPTool::qualified_name

**Syntax:**
```rs
pub fn qualified_name(&self) -> String;
```

**Description:**
Constructs a fully qualified identifier for the tool by combining the server name and the specific tool name. The resulting string follows the format `server_name/tool_name`.

**Returns:**
A formatted `String` representing the unique path of the tool within its server context.

**Example:**
```rs
// Assuming self.server_name = "weather" and self.mcp_tool.name = "get_forecast"
let name = tool.qualified_name(); 
// Result: "weather/get_forecast"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [McpTool](McpTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
