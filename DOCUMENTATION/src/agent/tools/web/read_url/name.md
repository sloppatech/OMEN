## name

**Syntax:**
```rs
fn name(&self) -> &str
```

**Description:**
Returns the string identifier for this tool instance, used to reference it within the agent system.

**Returns:**
The literal string "read_url".

**Example:**
```rs
let tool = ReadUrlTool::new();
assert_eq!(tool.name(), "read_url");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ReadUrlTool](ReadUrlTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
