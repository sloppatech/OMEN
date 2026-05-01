## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String>
```

**Description:**
Generates a lightweight map of the codebase by listing indexed files and their top-level symbols (functions, structs, etc.) or performing a direct filesystem walk if no database is available.

**Parameters:**
- `args` — A JSON object containing optional parameters:
  - `path` (`String`, default `"."`) — The root directory to scan.
  - `max_files` (`u64`, default `200`) — Maximum number of files to include in the output.
- `security` — Configuration used to validate that the requested path is safe.
- `config` — System configuration determining whether to use a Postgres database or perform a local file walk.

**Returns:**
A newline-separated string containing file paths and their associated top-level symbols, or an error message if the index is empty.

**Example:**
```rs
// Output for Postgres backend:
./src/main.rs
  [fn] main
  [struct] AppConfig
./src/lib.rs
  [enum] Result

// Output for Sqlite/backend file fallback:
./src/agent/tools/index.rs
./src/agent/tools/mod.rs
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [schema](schema.md)
- [RepoMapLiteTool](RepoMapLiteTool.md)
- [name](name.md)
- [description](description.md)
<!-- OMEN:SEE_ALSO:END -->
