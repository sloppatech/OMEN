## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, config: &Config) -> Result<String>
```

**Description:**
Executes a full-text search across local documentation databases based on provided query parameters. It supports searching both project-specific and global documentation scopes depending on the configuration settings.

**Parameters:**
- `args` — JSON object containing search constraints (`query`, `scope`, `max_results`).
- `_security` — Security configuration (currently unused for this tool).
- `config` — Application configuration determining the storage backend (Postgres or SQLite).

**Returns:**
A formatted string listing matching documentation hits, including scope, crate, path, and snippets. Returns an error message if no documents are found or on database failure.

**Example:**
```rs
// Arguments passed via JSON tool call
{
  "query": "async function",
  "scope": "both",
  "max_results": 10
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [schema](schema.md)
- [DocsSearchTool](DocsSearchTool.md)
- [name](name.md)
- [description](description.md)
<!-- OMEN:SEE_ALSO:END -->
