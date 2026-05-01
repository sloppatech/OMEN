## name

**Syntax:**
```rs
fn name(&self) -> &str;
```

**Description:**
Returns the unique identifier string for this file system tool instance.

**Returns:**
The literal string "read_file".

**Example:**
```rs
let reader = ReadFileTool::new();
assert_eq!(reader.name(), "read_file");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [FileReadTool](FileReadTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
