## name

**Syntax:**
```rs
pub fn name(&self) -> &str;
```

**Description:**
Returns the string identifier for this tool, which is used to reference it within the agent's context.

**Parameters:**
- (none)

**Returns:**
A static string slice `"context_status"` identifying the tool's type.

**Example:**
```rs
let tool_name = context_status.name();
// tool_name == "context_status"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ContextStatusTool](ContextStatusTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
