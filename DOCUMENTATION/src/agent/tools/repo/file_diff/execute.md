## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, _config: &Config) -> Result<String>
```

**Description:**
Generates a unified diff between the current file content and proposed new content after validating the path against security constraints. Returns a formatted string detailing line-level changes or indicating if no differences exist.

**Parameters:**
- `args` — A JSON object containing:
  - `path`: The target file path (string).
  - `new_content`: The proposed file contents as a string.
  - `context_lines`: Optional integer specifying the number of context lines to include around changes (default is 3).
- `security` — Reference to `SecurityConfig` used to validate that the target path is safe for modification.
- `_config` — Reference to global configuration (unused in this implementation).

**Returns:**
A string containing:
1. A status message if the content is identical or no line-level differences are found.
2. A unified diff format string (`---` and `+++` headers followed by hunks) describing the changes between old and new content.

**Example:**
```rs
// Usage example assuming args contain valid JSON:
let result = execute(
    serde_json::json!({
        "path": "/src/main.rs",
        "new_content": "// New comment\nfn main() {}",
        "context_lines": 5
    }),
    &security_config,
    &config
).await?;

// Output might look like:
/*
--- /src/main.rs
+++ /src/main.rs (proposed)
@@ -1,2 +1,3 @@
-// Old comment
+// New comment
 fn main() {}
*/
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [unified_diff_hunks](unified_diff_hunks.md)
- [FileDiffTool](FileDiffTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [Op](Op.md)
<!-- OMEN:SEE_ALSO:END -->
