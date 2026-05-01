## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, _config: &Config) -> Result<String>
```

**Description:**
Executes a `git diff` command based on provided arguments to show differences between commits or working tree states. Validates paths for security before execution and returns the diff output as a string.

**Parameters:**
- `args` — JSON object containing optional parameters:
  - `path` (string) — Directory path to run diff in (default: ".")
  - `staged` (bool) — Include staged changes (default: false)
  - `context_lines` (u64) — Number of context lines around diffs (default: 3)
  - `commit` (string) — Commit hash to compare against
  - `files` (array) — Specific files to include in diff
- `security` — Security configuration for path validation
- `_config` — Configuration settings (unused parameter)

**Returns:**
String containing the git diff output, or "No differences." if no changes exist. Errors on invalid paths or command failure.

**Example:**
```rs
// Show staged changes with 5 context lines
let result = tool.execute(serde_json::json!({
    "staged": true,
    "context_lines": 5
}), &security, &config).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [GitDiffTool](GitDiffTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
<!-- OMEN:SEE_ALSO:END -->
