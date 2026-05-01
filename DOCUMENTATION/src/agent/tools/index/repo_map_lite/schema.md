## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value
```

**Description:**
Returns a JSON schema describing the parameters accepted by the `repo_map_lite` tool. The schema defines the structure for specifying a root path, output representation mode, and file limits.

**Parameters:**
- None (method instance on `&self`).

**Returns:**
A `serde_json::Value` containing an object with `type`, `properties`, and `required` fields defining the tool's configuration options.

**Example:**
```rs
let tool = RepoMapLite { /* ... */ };
let json_schema: serde_json::Value = tool.schema();
// Returns: {"type":"object","properties":{"path":{...},"representation":{...},"max_files":{...}},"required":[]}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [RepoMapLiteTool](RepoMapLiteTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
