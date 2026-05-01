## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value
```

**Description:**
Returns a JSON schema object defining the expected parameters for adding memory, including tier, scope, content, tags, and embedding options. It specifies required fields ("tier", "content") and optional configuration for vector database integration.

**Parameters:**
- `&self` — The instance of the tool calling this method (no explicit parameter in signature).

**Returns:**
A `serde_json::Value` containing a JSON object that describes the schema structure, including property definitions, types, descriptions, and required fields.

**Example:**
```rs
let result = tool.schema();
// Result contains: {"type": "object", "properties": {...}, "required": ["tier", "content"]}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MemoryAddTool](MemoryAddTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
