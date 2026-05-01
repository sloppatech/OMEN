## current_version

**Syntax:**
```rs
pub fn current_version(cat: &crate::agent::tool_mcp_catalog::McpToolCatalog) -> usize
```

**Description:**
Retrieves the current version index from the specified MCP tool catalog.

**Parameters:**
- `cat` — Reference to the MCP tool catalog instance.

**Returns:**
A `usize` value representing the current version number.

**Example:**
```rs
let version = current_version(&catalog);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [set_tools](set_tools.md)
- [descriptions](descriptions.md)
<!-- OMEN:SEE_ALSO:END -->
