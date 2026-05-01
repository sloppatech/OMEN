## name

**Syntax:**
```rs
fn name(&self) -> &str
```

**Description:**
Returns the identifier string for the memory deletion tool, used to register and identify the operation.

**Returns:**
The static string `"memory_delete"`.

**Example:**
```rs
// Usage in a match statement or registration:
let tool_name = memory_tool.name();
assert_eq!(tool_name, "memory_delete");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MemoryDeleteTool](MemoryDeleteTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
