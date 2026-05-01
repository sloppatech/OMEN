## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, _config: &Config) -> Result<String>
```

**Description:**
Executes a file search operation using regex pattern matching across files in specified directories. Returns formatted match results with line numbers and context, or an appropriate message when no matches are found. Supports path validation via security configuration and configurable result limits.

**Parameters:**
- `args` — JSON object containing search parameters (`pattern`, `path`, `glob_filter`, `case_insensitive`, `context_lines`, `max_results`)
- `security` — Security configuration for validating file paths against allowed directories
- `_config` — Configuration reference (unused in this method)

**Returns:**
Formatted string containing match results with line numbers and content, or a message indicating no matches found. Limited to max_results entries (default: 50).

**Example:**
```rs
// Search for "error" in logs directory with 2 context lines
let result = tool.execute(serde_json::json!({
    "pattern": "error",
    "path": "/var/log",
    "context_lines": 2,
    "max_results": 10
}), &security_config, &config).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [GrepFilesTool](GrepFilesTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
<!-- OMEN:SEE_ALSO:END -->
