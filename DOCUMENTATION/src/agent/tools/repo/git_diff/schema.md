## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value
```

**Description:**
Returns a JSON Schema object describing the parameters for the `git_diff` tool. It defines optional fields for repository path, staging state, commit range, file filtering, and context lines.

**Parameters:**
- None (method takes no arguments).

**Example:**
```rs
let schema_value = git_tool.schema();
// Returns: {"type":"object","properties":{"path":{...},"staged":{...}, ...}, "required":[]}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [GitDiffTool](GitDiffTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
