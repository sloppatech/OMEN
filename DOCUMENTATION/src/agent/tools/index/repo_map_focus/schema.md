## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value
```

**Description:**
Returns a JSON Schema object defining the configuration parameters for the repository map focus tool. The schema enforces that a list of file paths is provided and describes optional settings for dependency inclusion, output representation, and AST truncation limits.

**Parameters:**
- `&self` — The instance on which the schema is requested.

**Returns:**
A `serde_json::Value` containing the JSON schema with properties: `files`, `include_deps`, `representation`, `ast_max_nodes`, `ast_max_output_chars`, and `ast_max_leaf_text_len`.

**Example:**
```rs
let s = repo_map_focus.schema();
// Resulting structure includes "required": ["files"] and type definitions for all options.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [RepoMapFocusTool](RepoMapFocusTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
