## set_tools

**Syntax:**
```rs
pub fn set_tools(cat: &crate::agent::tool_mcp_catalog::McpToolCatalog, tools: Vec<Arc<dyn Tool>>)
```

**Description:**
Assigns a new collection of tools to the specified `McpToolCatalog`, updating the registry's available toolset. This function wraps the underlying catalog's `set_tools` method to provide a convenient entry point for configuration.

**Parameters:**
- `cat` — The mutable reference to the `McpToolCatalog` instance that will receive the new tools.
- `tools` — A vector of smart pointers (`Arc<dyn Tool>`) representing the tools to be registered in the catalog.

**Example:**
```rs
// minimal usage example
let mut catalog = get_or_create_catalog();
let my_tools: Vec<Arc<dyn Tool>> = vec![arc_tool_a, arc_tool_b];
set_tools(&catalog, my_tools);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [current_version](current_version.md)
- [descriptions](descriptions.md)
<!-- OMEN:SEE_ALSO:END -->
