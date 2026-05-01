## name

**Syntax:**
```rs
fn name(&self) -> &str;
```

**Description:**
Retrieves the unique identifier string for this tool instance, which is used to reference the file comparison functionality.

**Returns:**
The static string literal `"file_diff"`.

**Example:**
```rs
let tool = FileDiff::new();
let id: &str = tool.name(); // Returns "file_diff"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [FileDiffTool](FileDiffTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [unified_diff_hunks](unified_diff_hunks.md)
- [Op](Op.md)
<!-- OMEN:SEE_ALSO:END -->
