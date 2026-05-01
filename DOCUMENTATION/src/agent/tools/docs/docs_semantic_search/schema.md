## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value
```

**Description:**
Returns a JSON object defining the input parameters and constraints for the semantic search tool. It specifies required fields like the search query and optional filters such as scope or target crate.

**Parameters:**
- No parameters (method takes `&self`).

**Returns:**
A `serde_json::Value` containing the schema definition, including properties for `query`, `max_results`, `scope`, and `crate`.

**Example:**
```rs
// Usage example in Rust context
let tool = SemanticSearchTool::new();
let json_schema = tool.schema();
println!("{}", json_schema["properties"]["query"]); // Output: {"type":"string","description":"Search query."}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocsSemanticSearchTool](DocsSemanticSearchTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
