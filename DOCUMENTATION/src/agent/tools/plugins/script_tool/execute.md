## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, _config: &Config) -> Result<String>
```

**Description:**
Spawns a shell process to run a configured command, passing serialized JSON arguments via standard input.

**Parameters:**
- `args` — The JSON payload sent to the command's standard input stream.
- `_security` — Security configuration passed for potential validation (unused).
- `_config` — Plugin configuration passed for context (unused).

**Returns:**
The command output on success, or an error if execution fails. Returns stdout unless empty, in which case stderr content is returned instead.

**Example:**
```rs
let result = tool.execute(json!({"key": "value"}), &sec, &cfg).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [ScriptToolManifest](ScriptToolManifest.md)
- [ScriptTool](ScriptTool.md)
- [description](description.md)
- [schema](schema.md)
- [load_script_tools](load_script_tools.md)
<!-- OMEN:SEE_ALSO:END -->
