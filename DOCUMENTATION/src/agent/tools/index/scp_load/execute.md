## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, _config: &Config) -> Result<String>
```

**Description:**
Loads and processes an SCP file based on the specified mode. The function accepts either a direct file path or a hash to locate the data, then returns content formatted as raw JSON, a prompt string, or a summary view.

**Parameters:**
- `args` — JSON object containing configuration keys: `mode` (output type), `output_dir` (default directory), and either `path` or `hash`.
- `security` — Reference to `SecurityConfig` used to validate file system paths.
- `_config` — Reference to `Config` (unused).

**Returns:**
Description of the return value: Returns the processed content as a string on success, or an error result if the file is missing, invalid JSON, or required arguments are omitted.

**Example:**
```rs
// Load SCP data using a hash and render as prompt
let args = serde_json::json!({ "mode": "prompt", "hash": "file123" });
let result: String = agent.execute(args, &security, &config).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [render_scp_summary](render_scp_summary.md)
- [render_scp_as_prompt](render_scp_as_prompt.md)
- [ScpLoadTool](ScpLoadTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
<!-- OMEN:SEE_ALSO:END -->
