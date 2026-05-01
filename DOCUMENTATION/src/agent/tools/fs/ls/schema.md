## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value
```

**Description:**
Returns a JSON object representing the input interface for this tool, defining available parameters and their types.

**Returns:**
A `serde_json::Value` containing an object with "type" (object), "properties" (defining 'path'), and "required" arrays.

**Example:**
```rs
let s = tool.schema();
// Returns: {"type": "object", "properties": { "path": { ... } }, "required": []}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LsTool](LsTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
