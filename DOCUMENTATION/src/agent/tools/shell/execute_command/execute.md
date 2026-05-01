## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, _config: &Config) -> Result<String>
```

**Description:**
Executes a shell command after validating it against security allowlists for both global and session-specific permissions. It returns the combined standard output and error streams from the executed process.

**Parameters:**
- `args` — A JSON object containing the command to execute (must include a "command" key).
- `security` — The configuration object defining allowed commands and session-specific overrides.
- `_config` — Unused configuration parameter reserved for future extensibility.

**Returns:**
A formatted string containing both standard output and standard error separated by headers, or an error if the command is blocked or execution fails.

**Example:**
```rs
// Assuming 'execute' is called on a tool instance:
let result = tool_instance.execute(
    json!({ "command": "ls -la" }),
    &security_config,
    &config
).await?;
println!("{}", result);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ShellTool](ShellTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
<!-- OMEN:SEE_ALSO:END -->
