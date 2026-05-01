## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String>
```

**Description:**
Asynchronously indexes Rust source files within a specified directory into the configured storage backend. It computes file changes based on cache keys and updates the database with new chunks, symbols, and tags while emitting system events for progress tracking.

**Parameters:**
- `args` — A JSON object containing index parameters: `path` (directory to scan, default ".") and `force` (boolean to skip change detection).
- `security` — Configuration used to validate the target directory path against security constraints.
- `config` — System configuration specifying the storage backend (e.g., Postgres or SQLite) and connection settings.

**Returns:**
A descriptive string indicating the number of files indexed versus the total discovered, or an error message if a supported backend is unavailable.

**Example:**
```rs
// Trigger indexing for current directory with default settings
let result = codebase_indexer.execute(
    serde_json::json!({"path": ".", "force": false}),
    &security_config,
    &config
).await?;
println!("{}", result); // Output: "Indexed 42 files (150 total discovered)"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [schema](schema.md)
- [CodebaseIndexTool](CodebaseIndexTool.md)
- [name](name.md)
- [description](description.md)
<!-- OMEN:SEE_ALSO:END -->
