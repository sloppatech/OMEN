## name

**Syntax:**
```rs
fn name(&self) -> &str;
```

**Description:**
Retrieves the canonical identifier string for this tool instance.

**Returns:**
A string slice containing "execute_command".

**Example:**
```rs
let id = my_tool.name();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ShellTool](ShellTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
