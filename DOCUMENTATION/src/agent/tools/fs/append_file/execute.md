## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String>
```

**Description:**
Asynchronously appends text content to a specified file on the filesystem. It enforces strict self-modification gating rules when invoked by the agent to prevent unsafe direct edits without a plan.

**Parameters:**
- `args` — A JSON object containing the operation parameters:
  - `path` (string): The target file path.
  - `content` (string): The text data to append.
  - `__omen_tool_origin` (optional string): Identifies the caller; defaults to "agent" if omitted, triggering self-modification checks.
- `security` — Configuration defining security policies and session escape hatches for file operations.
- `config` — System configuration determining if self-modification gating is enabled.

**Returns:**
A string message indicating success, formatted as `"Appended {N} bytes to {path}"`, where N is the length of the content written. Returns an error if validation fails or security policies are violated.

**Example:**
```rs
// Appends "Hello World" to /tmp/log.txt
let result = execute(
    serde_json::json!({
        "path": "/tmp/log.txt",
        "content": "Hello World\n",
        "__omen_tool_origin": "user_script"
    }),
    &security,
    &config
).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [FileAppendTool](FileAppendTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
<!-- OMEN:SEE_ALSO:END -->
