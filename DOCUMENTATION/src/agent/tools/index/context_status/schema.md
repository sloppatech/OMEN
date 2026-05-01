## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value;
```

**Description:**
Returns a JSON object defining the tool's schema, representing an empty input structure with no properties or required fields.

**Example:**
```rust
let json = tool.schema();
// Returns: {"type": "object", "properties": {}, "required": []}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ContextStatusTool](ContextStatusTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
