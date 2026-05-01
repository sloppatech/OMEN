## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value;
```

**Description:**
Returns a JSON schema object defining the expected parameters and validation rules for memory search operations. The schema specifies required fields, optional filters, and default values for the search interface.

**Parameters:**
- `&self` — Reference to the current instance (no external arguments).

**Returns:**
A `serde_json::Value` containing a structured JSON object with "type", "properties", and "required" keys defining the schema constraints.

**Example:**
```rs
let json = tool.schema();
// Returns: {"type":"object","properties":{"query":{"type":"string"...}},"required":["query"]}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MemorySearchTool](MemorySearchTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
