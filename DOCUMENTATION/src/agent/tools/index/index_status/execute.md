## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String>
```

**Description:**
Validates the provided path and checks the synchronization status of the codebase index against the current files on disk. It compares the indexed catalog with existing `.rs` files to determine if the index is up-to-date or stale, returning a summary string.

**Parameters:**
- `args` — A JSON object containing the `path` configuration key (defaults to ".").
- `security` — Configuration used to validate and resolve the target directory path securely.
- `config` — System configuration determining the storage backend (Postgres or SQLite) for the index.

**Returns:**
A status string indicating whether the index is current, along with counts of indexed files, disk files, modified entries, deleted files, and cached unchanged files. If using an unsupported backend like SQLite, it returns an error instead.

**Example:**
```rs
// Usage within a tool execution context
let args = serde_json::json!({ "path": "/src/project" });
let status: String = execute(&args, &security_config, &system_config).await?;
println!("{}", status); // Output: "Index is stale. 150 files indexed, 152 on disk..."
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [schema](schema.md)
- [IndexStatusTool](IndexStatusTool.md)
- [name](name.md)
- [description](description.md)
<!-- OMEN:SEE_ALSO:END -->
