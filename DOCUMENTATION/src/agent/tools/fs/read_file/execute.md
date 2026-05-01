## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, _config: &Config) -> Result<String>
```

**Description:**
Reads a file from the filesystem with optional line-range constraints, applying path validation and security checks before returning content. It supports caching and rate-limiting to prevent repeated reading of unchanged files.

**Parameters:**
- `args` — JSON object containing:
  - `path` (string) — Path to the file to read.
  - `start_line` (integer, optional) — Starting line number (1-based).
  - `end_line` (integer, optional) — Ending line number (inclusive).
- `security` — Security configuration used for path validation and access control.
- `_config` — Global configuration (unused in this function).

**Returns:**
A formatted string containing the file content or a status message indicating caching/blocking results. Errors are returned if the path is invalid, lines exceed bounds, or security checks fail.

**Example:**
```rs
let result = execute(
    json!({ "path": "/etc/passwd", "start_line": 1, "end_line": 5 }),
    &security_config,
    &config
).await?;
// Returns: "File: /etc/passwd\nLines 1-5 of 30\n\nroot:x:0:0..."
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [FileReadTool](FileReadTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
<!-- OMEN:SEE_ALSO:END -->
