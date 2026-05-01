## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String>
```

**Description:**
Lists SCP artifacts or files by querying a database inventory first, falling back to scanning a local directory if the DB is unavailable or empty.

**Parameters:**
- `args` — JSON object containing optional keys 'output_dir' (default "./SCP") and 'max' (default 50).
- `security` — Security configuration used to validate file system paths.
- `config` — Application configuration used for database-backed artifact queries.

**Returns:**
A formatted string listing artifacts or files with metadata, or an informational message if the directory is invalid or empty; wrapped in a Result for I/O errors.

**Example:**
```rs
// Example args structure passed to this function
{
  "output_dir": "./SCP",
  "max": 50
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScpListTool](ScpListTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
<!-- OMEN:SEE_ALSO:END -->
