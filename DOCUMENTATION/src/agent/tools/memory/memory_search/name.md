## name

**Syntax:**
```rs
fn name(&self) -> &str;
```

**Description:**
Returns the constant string identifier `"memory_search"` for this tool instance.

**Parameters:**
None

**Returns:**
A reference to the static string slice containing the tool's name.

**Example:**
```rs
let tool = MemorySearch::new();
assert_eq!(tool.name(), "memory_search");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MemorySearchTool](MemorySearchTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
