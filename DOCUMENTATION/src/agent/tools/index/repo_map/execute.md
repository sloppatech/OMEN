## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String>
```

**Description:**
Generates a repository map by indexing code entities based on the provided arguments and storage configuration. It validates the target filesystem path against security rules before querying the configured database backend (Postgres/SQLite).

**Parameters:**
- `args` — JSON object containing parameters: `path` (directory root), `max_tokens`, `mentioned_idents`, and `chat_files`.
- `security` — Security configuration used to validate access permissions for the target path.
- `config` — Application configuration defining storage backends and indexer settings.

**Returns:**
A string containing the generated repository map, or a status message indicating if the index is empty or unsupported (e.g., SQLite).

**Example:**
```rs
// Conceptual args structure for tool invocation
{
    "path": "./src",
    "max_tokens": 2048,
    "mentioned_idents": ["main", "init"],
    "chat_files": []
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [schema](schema.md)
- [RepoMapTool](RepoMapTool.md)
- [name](name.md)
- [description](description.md)
<!-- OMEN:SEE_ALSO:END -->
