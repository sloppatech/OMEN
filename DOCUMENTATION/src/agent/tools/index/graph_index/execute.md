## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String>
```

**Description:**
Scans a directory for source files matching specific extensions and indexes their symbols (functions, types) into a graph store. It computes intra-file references and calls using tree-sitter parsers while respecting cache keys to skip unchanged files unless forced.

**Parameters:**
- `args` — A JSON object containing `path` (string), `force` (boolean), and `extensions` (array of strings).
- `security` — The security configuration used to validate the target path against traversal restrictions.
- `config` — The application configuration determining the storage backend (SQLite or Postgres) and other runtime settings.

**Returns:**
A summary string detailing the number of files scanned, indexed, skipped, total symbols extracted, and edges created.

**Example:**
```rs
// Index all Rust files in /src with force enabled
let args = serde_json::json!({
    "path": "/src",
    "force": true,
    "extensions": ["rs"]
});
let result = graph_index_tool.execute(args, &security_config, &app_config).await?;
println!("{}", result); // Output: "graph_index: 10 files scanned, 5 indexed, 5 skipped..."
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [schema](schema.md)
- [rust_test_tags](rust_test_tags.md)
- [rust_mod_targets](rust_mod_targets.md)
- [resolve_rust_mod](resolve_rust_mod.md)
- [GraphIndexTool](GraphIndexTool.md)
- [description](description.md)
- [rust_test_tags_detects_test_and_tokio_test](rust_test_tags_detects_test_and_tokio_test.md)
<!-- OMEN:SEE_ALSO:END -->
