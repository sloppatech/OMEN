## Tool

**Syntax:**
```rs
pub trait Tool: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn schema(&self) -> serde_json::Value;
    async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String>;
}
```

**Description:**
Defines the interface for all available tools in the agent system. It ensures thread safety via `Send + Sync` bounds and requires implementations to provide metadata and execution logic.

**Parameters:**
- `args` — The input arguments passed to the tool, formatted as a JSON value.
- `security` — A reference to the current security configuration for access control checks.
- `config` — A reference to the global system configuration.

**Returns:**
A `Result<String>` containing the tool's output string on success, or an error description if execution fails.

**Example:**
```rs
// Minimal implementation example
pub struct MyTool;

impl Tool for MyTool {
    fn name(&self) -> &str { "my_tool" }
    fn description(&self) -> &str { "Does something useful." }
    fn schema(&self) -> serde_json::Value { json!({}) }
    
    async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, _config: &Config) -> Result<String> {
        Ok(format!("Processed with args: {:?}", args))
    }
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CodeRepresentation](CodeRepresentation.md)
- [parse_representation](parse_representation.md)
- [ToolCall](ToolCall.md)
- [validate_path](validate_path.md)
- [WebSearchState](WebSearchState.md)
- [append_error_log](append_error_log.md)
- [pg_connect](pg_connect.md)
- [ReadTracker](ReadTracker.md)
<!-- OMEN:SEE_ALSO:END -->
