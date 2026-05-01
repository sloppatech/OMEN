## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value { ... }
```

**Description:**
Returns a JSON schema object defining the parameters for the git log tool. It specifies valid properties such as repository path, commit count limits, branch selection, file filtering, and output formatting options.

**Parameters:**
- `self` — The instance of the agent tool calling this method.

**Returns:**
A `serde_json::Value` containing a JSON object that describes the expected input structure, including types for each property (string, integer, boolean, array) and their descriptions.

**Example:**
```rs
let schema_val = my_git_log_tool.schema();
// Result: {"type":"object","properties":{...},"required":[]}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [GitLogTool](GitLogTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
