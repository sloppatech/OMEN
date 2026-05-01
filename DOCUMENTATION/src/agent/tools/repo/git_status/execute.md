## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, _config: &Config) -> Result<String>
```

**Description:**
Executes the `git status --short --branch` command within a validated directory path. Returns a clean message if no changes exist, or the formatted git output otherwise.

**Parameters:**
- `args` — A JSON value containing configuration arguments; expects a `"path"` key to specify the target repository directory. Defaults to "." if omitted.
- `security` — A reference to `SecurityConfig` used to validate and sanitize the requested file path against security policies.
- `_config` — A reference to `Config` (unused in this implementation).

**Returns:**
A `Result<String>` containing either a clean status message ("Working tree clean.") or the raw output of the git command, or an error if execution fails.

**Example:**
```rs
// Usage within a Rust async context
let result = tool.execute(serde_json::json!({"path": "/repo/project"}), &security_cfg, &config).await?;
println!("{}", result); // Prints "On branch main\n M src/main.rs" or "Working tree clean."
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [GitStatusTool](GitStatusTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
<!-- OMEN:SEE_ALSO:END -->
