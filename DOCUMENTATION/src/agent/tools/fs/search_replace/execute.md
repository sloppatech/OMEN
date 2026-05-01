## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String>
```

**Description:**
Performs a search and replace operation on a file's contents with optional fuzzy matching and safety checks. It validates the target path, ensures the file hasn't been modified externally (staleness check), applies the transformation atomically to prevent data loss, and returns a status message indicating success or failure.

**Parameters:**
- `args` — A JSON object containing:
  - `__omen_tool_origin` (optional) — Source identifier used for self-modification gating. Defaults to "agent".
  - `path` (required) — String path to the file to modify.
  - `search` (required) — The substring or pattern to find within the file content.
  - `replace` (required) — The string to replace the found search term with.
  - `require_unique` (optional) — Boolean flag (default: true). If true, requires exactly one unique match; otherwise allows multiple replacements or fails if ambiguous.
  - `fuzzy_threshold` (optional) — Float value (default: 0.88) controlling the tolerance for fuzzy matching during search.
- `security` — Configuration object providing access to security policies and session flags (e.g., `session_allow_unsafe_selfmod`).
- `config` — Application configuration including self-modification gating settings (`selfmod.enabled`).

**Returns:**
A `Result<String>` containing a status message on success, or an error if the operation fails due to validation issues, missing content, stale file state, or inability to perform the replacement.

**Example:**
```rs
let args = serde_json::json!({
    "path": "/tmp/example.txt",
    "search": "Hello World",
    "replace": "Goodbye World",
    "require_unique": true,
    "fuzzy_threshold": 0.9
});

// Assuming `self`, `security`, and `config` are initialized:
let result = execute(&self, args, &security, &config).await?;
println!("{}", result); // Output: Successfully applied search/replace to /tmp/example.txt
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SearchReplaceTool](SearchReplaceTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
<!-- OMEN:SEE_ALSO:END -->
