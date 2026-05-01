## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String>
```

**Description:**
Performs an atomic write operation to a file system path after validating input and checking for self-modification constraints. It ensures data integrity using temporary files and provides warnings if the target file has changed since its last read.

**Parameters:**
- `args` — A JSON object containing `path` (string) and `content` (string), optionally including `__omen_tool_origin`.
- `security` — Configuration determining access rights, path validation rules, and self-modification safety flags.
- `config` — System configuration used to check the `selfmod` gating setting.

**Returns:**
A string message indicating success (e.g., "Successfully wrote to /path") or a stale file warning prefixed to the message.

**Example:**
```rs
// Example usage context (pseudo-code)
let result = tool.execute(
    serde_json::json!({
        "__omen_tool_origin": "user",
        "path": "/tmp/example.txt",
        "content": "Hello, World!"
    }),
    &security_config,
    &system_config
).await?;
println!("{}", result); // Output: Successfully wrote to /tmp/example.txt
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [FileWriteTool](FileWriteTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
<!-- OMEN:SEE_ALSO:END -->
