## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value
```

**Description:**
Returns a JSON schema object defining the expected parameters for the `docs_ingest_rustdoc` tool configuration. It specifies required inputs such as the file path and optional settings for scope, crate override, vector database embedding, and item limits.

**Parameters:**
- `&self` — The instance of the tool context (implicit).

**Returns:**
A `serde_json::Value` containing an object with "type", "properties" describing each parameter's type and description, and a "required" array listing mandatory fields.

**Example:**
```rs
let schema_val = tool.schema();
// Returns: {"type":"object","properties":{"path":{"type":"string","description":"Path to rustdoc JSON file."}, ... }, "required":["path"]}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocsIngestRustdocJsonTool](DocsIngestRustdocJsonTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
