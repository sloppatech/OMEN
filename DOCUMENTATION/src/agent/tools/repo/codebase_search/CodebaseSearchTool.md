## CodebaseSearchTool

**Syntax:**
```rs
pub struct CodebaseSearchTool;
```

**Description:**
A marker type representing a tool designed for searching codebases. This empty struct acts as a type identifier to dispatch specific search logic within the agent's tool execution framework.

**Parameters:**
None.

**Returns:**
N/A (This is a struct definition, not a function).

**Example:**
```rs
// Usage typically involves instantiating or matching on this type in an enum of tools
let tool = CodebaseSearchTool;
match tool {
    // execute search logic
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
