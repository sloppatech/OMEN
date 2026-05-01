## name

**Syntax:**
```rs
pub fn name(&self) -> &'static str
```

**Description:**
Returns the identifier string for this tool, which is used to reference the `repo_map_lite` functionality.

**Parameters:**
- None

**Returns:**
A static string slice `"repo_map_lite"`.

**Example:**
```rs
let tool_name = repo_map_tool.name();
// tool_name == "repo_map_lite"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [RepoMapLiteTool](RepoMapLiteTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
