## description

**Syntax:**
```rs
pub fn description(&self) -> &str;
```

**Description:**
Returns a text string explaining that this tool shows a unified diff between the current file content and a proposed new version. It is designed for previewing changes before executing `write_file` or `search_replace` operations.

**Parameters:**
None

**Example:**
```rs
let msg = tool.description();
println!("{}", msg); // Output: Show a unified diff...
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [FileDiffTool](FileDiffTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
- [unified_diff_hunks](unified_diff_hunks.md)
- [Op](Op.md)
<!-- OMEN:SEE_ALSO:END -->
