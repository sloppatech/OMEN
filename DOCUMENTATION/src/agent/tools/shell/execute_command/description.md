## description

**Syntax:**
```rs
fn description(&self) -> &str
```

**Description:**
Retrieves the metadata string that defines the purpose and execution constraints of this shell command tool.

**Returns:**
A string reference containing instructions indicating usage for building, testing, or running code via allowed shell commands only.

**Example:**
```rs
let tool_desc = shell_tool.description();
// Returns: "Execute a shell command..."
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ShellTool](ShellTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
