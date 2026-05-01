## set_tools

**Syntax:**
```rs
pub fn set_tools(&self, tools: Vec<Arc<dyn Tool>>)
```

**Description:**
Replaces the current list of available tools with a new collection and increments the internal version counter to signal an update.

**Parameters:**
- `tools` — The new vector of tool instances (`Arc<dyn Tool>`) to replace the existing set.

**Example:**
```rs
// Update the agent's toolset with a new list of capabilities
agent.set_tools(new_tool_list);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpToolCatalog](McpToolCatalog.md)
- [new](new.md)
- [current_version](current_version.md)
- [descriptions](descriptions.md)
- [snapshot](snapshot.md)
<!-- OMEN:SEE_ALSO:END -->
