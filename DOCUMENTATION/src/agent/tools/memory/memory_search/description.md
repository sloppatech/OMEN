## description

**Syntax:**
```rs
fn description(&self) -> &str;
```

**Description:**
Returns a text string describing the memory search tool's capabilities, including support for text/semantic search and scope filtering (global or project).

**Returns:**
A static string literal detailing the available search scopes and filter options.

**Example:**
```rs
// Retrieve the tool description from an instance
let help_text = memory_search_tool.description();
println!("Tool info: {}", help_text);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MemorySearchTool](MemorySearchTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
