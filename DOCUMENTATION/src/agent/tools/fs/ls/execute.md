## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, _config: &Config) -> Result<String>
```

**Description:**
Asynchronously lists the contents of a directory specified in `args`. It validates the path against security constraints and returns a formatted string listing files and subdirectories.

**Parameters:**
- `args` — A JSON value containing the target directory under the key `"path"`. If missing, defaults to the current directory (`.`).
- `security` — Configuration object used to validate whether the requested directory path is accessible under current security policies.
- `_config` — Unused configuration reference passed for API compatibility (prefixed with underscore to suppress unused warnings).

**Returns:**
A string listing entries in the format `[DIR] name` or `[FILE] name`, or a message indicating the directory is empty or inaccessible if no valid entries are found.

**Example:**
```rs
// Call from an async context
let result = tool.execute(serde_json::json!({"path": "/tmp"}), &security, &config).await?;
println!("{}", result); 
// Output: [DIR] subdir1\n[FILE] file.txt\n
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [LsTool](LsTool.md)
- [description](description.md)
- [schema](schema.md)
<!-- OMEN:SEE_ALSO:END -->
