## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String>
```

**Description:**
Executes a focused repository map query by retrieving symbol definitions and optional AST representations for specified files from the configured database storage backend. It handles path validation, dependency resolution, and formatting of results based on configuration flags.

**Parameters:**
- `args` — A JSON object containing `files` (array of paths), `include_deps` (boolean to query dependencies), `representation` (output format), and AST limits (`ast_max_nodes`, `ast_max_output_chars`, `ast_max_leaf_text_len`).
- `security` — A reference to the security configuration used for validating file paths before reading source content.
- `config` — A reference to the global application configuration, specifically determining the storage backend (Postgres or SQLite).

**Returns:**
A formatted string containing symbol listings and optional AST snippets for the requested files and their dependencies. Returns an error if no symbols are found, required arguments are missing, or a non-supported database backend is configured.

**Example:**
```rs
let result = agent.execute(
    json!({
        "files": ["src/main.rs", "src/utils/mod.rs"],
        "include_deps": true,
        "representation": "code"
    }),
    &security_config,
    &global_config
).await?;

println!("{}", result);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [schema](schema.md)
- [RepoMapFocusTool](RepoMapFocusTool.md)
- [name](name.md)
- [description](description.md)
<!-- OMEN:SEE_ALSO:END -->
