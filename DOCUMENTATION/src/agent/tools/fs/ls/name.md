## name

**Syntax:**
```rs
fn name(&self) -> &str
```

**Description:**
Returns the canonical identifier string for this agent tool. It is used to recognize the command within the system registry.

**Returns:**
A static string slice containing "ls".

**Example:**
```rs
let tool_name = ls_tool.name();
assert_eq!(tool_name, "ls");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LsTool](LsTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
