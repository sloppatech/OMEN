## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value
```

**Description:**
Returns a JSON Schema definition describing the input parameters for the git status tool. It defines an optional `path` object representing the repository root.

**Parameters:**
- None

**Example:**
```rs
// Returns: {"type": "object", "properties": {"path": {"type": "string", "description": "Repository root. Defaults to current working directory."}}, "required": []}
let json_val = git_status.schema();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [GitStatusTool](GitStatusTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
