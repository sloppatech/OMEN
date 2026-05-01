## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value
```

**Description:**
Returns a JSON object defining the input schema for the index status tool. The schema specifies an optional `path` parameter representing the root directory to check.

**Parameters:**
- None (Method takes no arguments; returns configuration metadata).

**Returns:**
A `serde_json::Value` containing a JSON structure with type "object" and a single property definition for `path`.

**Example:**
```rs
let value = instance.schema();
// Resulting JSON: {"type":"object","properties":{"path":{"type":"string","description":"Root directory to check. Defaults to current working directory."}},"required":[]}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [IndexStatusTool](IndexStatusTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
