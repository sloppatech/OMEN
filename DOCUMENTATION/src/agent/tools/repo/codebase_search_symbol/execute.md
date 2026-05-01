## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, config: &Config) -> Result<String>
```

**Description:**
Searches the codebase symbol database for symbols matching a specified name and optional kind filter. It supports exact or partial (prefix) matching and returns formatted results including path, line numbers, and signatures from a PostgreSQL backend.

**Parameters:**
- `args` — A JSON object containing:
  - `name` (string) — The symbol name to search for (required).
  - `kind` (string, optional) — Filter by specific kind of symbol.
  - `exact` (boolean, default false) — If true, perform exact match; otherwise, use prefix matching.
  - `max_results` (integer, default 20) — Maximum number of results to return (clamped between 1 and 100).
- `_security` — Security configuration context (unused in this function).
- `config` — System configuration containing the storage backend type.

**Returns:**
A formatted string listing matching symbols with their location details, or a message indicating no matches were found. Throws an error if the SQLite backend is used or required parameters are missing.

**Example:**
```rs
// Search for functions named "init" allowing partial match
let args = serde_json::json!({
    "name": "init",
    "kind": "function",
    "exact": false,
    "max_results": 10
});
let result: String = tool.execute(args, &security_config, &config).await?;
// Output: Symbols matching 'init':
// src/main.rs:42 [function] init
//   fn init() -> Result<()> { ...
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [schema](schema.md)
- [CodebaseSearchSymbolTool](CodebaseSearchSymbolTool.md)
- [description](description.md)
<!-- OMEN:SEE_ALSO:END -->
