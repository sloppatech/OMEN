## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value
```

**Description:**
Returns a JSON Schema object defining the parameters for the document ingestion tool. It specifies required fields like `root` and `crate`, along with optional configuration options for scope, format, vector storage embedding, and file limits.

**Parameters:**
- None (method takes only `self`)

**Returns:**
A `serde_json::Value` containing a JSON object describing the schema properties:
- `type`: "object"
- `properties`: Definitions for `root`, `crate`, `scope`, `format`, `embed`, and `max_files`.
- `required`: List containing `"root"` and `"crate"`.

**Example:**
```rs
// Retrieve the schema configuration
let config_schema = docs_tool.schema();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocsIngestDirectoryTool](DocsIngestDirectoryTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
