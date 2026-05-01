## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, config: &Config) -> Result<String>
```

**Description:**
Updates an existing memory item identified by its unique ID, allowing modification of its content and/or tags. The operation validates configuration flags and selects the appropriate storage backend (Postgres or SQLite) based on the `config` settings.

**Parameters:**
- `args` — JSON object containing update instructions (`id`, `scope`, optional `content`, `tags`).
- `_security` — Security configuration instance (unused in this implementation).
- `config` — Application configuration determining feature flags and storage backend selection.

**Returns:**
On success, returns a string message confirming the ID of the updated item; otherwise returns an error describing the failure reason.

**Example:**
```rs
let args = serde_json::json!({
    "id": "uuid-1234",
    "scope": "project",
    "content": "Updated memory content"
});
// execute(args, security, config).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [schema](schema.md)
- [MemoryUpdateTool](MemoryUpdateTool.md)
- [name](name.md)
- [description](description.md)
<!-- OMEN:SEE_ALSO:END -->
