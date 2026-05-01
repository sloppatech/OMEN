## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, config: &Config) -> Result<String>
```

**Description:**
Executes the context explanation tool by parsing configuration and JSON arguments to retrieve session or file-based SCP plans. It outputs a formatted summary of supplements and plan items, respecting line limits and fallback strategies for missing data.

**Parameters:**
- `args` — A JSON object containing execution parameters: `max_lines` (integer, default 120) to limit output, `session_id` or `__omen_session_id` to target a specific session.
- `_security` — Security configuration reference used for validation (not actively utilized in this scope).
- `config` — The global configuration object providing the SCP output directory path and other pipeline settings.

**Returns:**
A formatted string containing the session summary, supplements list, and plan items, truncated to the specified `max_lines`. Returns an error message if the output directory is missing or no valid plan files are found.

**Example:**
```rs
// Assuming a configured context_pipeline.output_dir exists with recent plans:
let args = serde_json::json!({ "max_lines": 50, "session_id": "sess-123" });
let result = tool.execute(args, &security, config).await?;
println!("{}", result); 
// Output starts with: Session: sess-123\nLast SCP: abc123...
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ContextExplainTool](ContextExplainTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
<!-- OMEN:SEE_ALSO:END -->
