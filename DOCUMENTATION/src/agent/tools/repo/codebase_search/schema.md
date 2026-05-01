## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value
```

**Description:**
Returns a JSON Schema object defining the input parameters for the codebase search tool. It validates required fields and describes optional configuration for query modes, path filtering, and result limits.

**Parameters:**
- `None` (Method takes no arguments other than the implicit receiver).

**Returns:**
A `serde_json::Value` containing a JSON object with schema definitions:
- `type`: Always "object".
- `properties`: Definitions for `query`, `mode`, `path_filter`, and `max_results`.
- `required`: A list containing only `"query"`.

**Example:**
```rs
let tool = codebase_search_tool;
let schema_json: serde_json::Value = tool.schema();
// Resulting JSON structure:
// {
//   "type": "object",
//   "properties": { ... },
//   "required": ["query"]
// }
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CodebaseSearchTool](CodebaseSearchTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
