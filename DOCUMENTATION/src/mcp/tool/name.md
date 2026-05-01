## name

**Syntax:**
```rs
fn name(&self) -> &str;
```

**Description:**
Returns a reference to the underlying MCP tool's name property as a string slice.

**Returns:**
A `&str` containing the display name of the tool.

**Example:**
```rs
let tool_name = my_tool.name();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpTool](McpTool.md)
- [qualified_name](qualified_name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
