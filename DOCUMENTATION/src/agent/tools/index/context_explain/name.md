## name

**Syntax:**
```rs
fn name(&self) -> &str
```

**Description:**
Returns the identifier string for this tool, which is used to reference it within the agent's context explanation logic.

**Parameters:**
None.

**Returns:**
The constant string `"context_explain"`.

**Example:**
```rs
let tool_name = my_tool.name();
// tool_name == "context_explain"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ContextExplainTool](ContextExplainTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
