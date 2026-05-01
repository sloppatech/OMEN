## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value
```

**Description:**  
Returns a JSON schema object describing the configuration parameters for the repository map tool.

**Parameters:**
- `path` — Root directory to map. Defaults to current working directory.
- `representation` — Reserved for future use (Phase 4); currently placeholder for code | ast_nit | hybrid modes. Output is symbol-based and representation-agnostic.
- `max_tokens` — Maximum tokens allowed in the map output. Defaults to 1024.
- `mentioned_idents` — Identifiers mentioned in the chat; used to boost relevance of related symbols.
- `chat_files` — Files currently present in the chat; used to increase their importance during mapping.

**Returns:**  
A `serde_json::Value` representing an object schema with defined properties and no required fields.

**Example:**
```rs
// Usage context: retrieving tool configuration schema
let config_schema = repo_map_tool.schema();
// Returns a JSON structure defining allowed parameters for the repo map operation
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [RepoMapTool](RepoMapTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
