## descriptions

**Syntax:**
```rs
pub fn descriptions(cat: &crate::agent::tool_mcp_catalog::McpToolCatalog) -> String
```

**Description:**
Retrieves a textual representation of tool descriptions contained within the provided MCP tool catalog.

**Parameters:**
- `cat` — A reference to an `McpToolCatalog` instance containing registered tools.

**Returns:**
A `String` containing the aggregated descriptions of all tools in the catalog.

**Example:**
```rs
let cat = McpToolCatalog::new();
let text = descriptions(&cat);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [set_tools](set_tools.md)
- [current_version](current_version.md)
<!-- OMEN:SEE_ALSO:END -->
