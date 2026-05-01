## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value
```

**Description:**
Returns a JSON object defining the input parameters required for the file search and replace operation tool. It specifies the expected types, descriptions, and requirement status for each argument.

**Parameters:**
- `&self` — The instance of the agent tool to query schema configuration from.

**Returns:**
A `serde_json::Value` containing a JSON object with "properties" defining `path`, `search`, `replace`, `require_unique`, and `fuzzy_threshold`, along with a list of "required" fields (`path`, `search`, `replace`).

**Example:**
```rs
// Returns: {
//   "type": "object",
//   "properties": { 
//     "path": { "type": "string", "description": "The path to the file to edit." },
//     "search": { "type": "string", "description": "The block of text to find..." },
//     "replace": { "type": "string", "description": "The block of text to replace..." },
//     "require_unique": { "type": "boolean", "description": "If true, refuse to apply when the search block matches multiple locations." },
//     "fuzzy_threshold": { "type": "number", "description": "Fuzzy match threshold (0.5–0.99)." }
//   },
//   "required": ["path", "search", "replace"]
// }
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SearchReplaceTool](SearchReplaceTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
