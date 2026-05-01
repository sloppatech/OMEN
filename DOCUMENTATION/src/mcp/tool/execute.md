## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, _config: &Config) -> Result<String>
```

**Description:**
Executes an MCP tool with the provided arguments and processes the raw JSON response into a sanitized string. It extracts text, image, and resource content while handling potential injection warnings and error states.

**Parameters:**
- `args` — The input arguments for the tool as a JSON value.
- `_security` — A reference to the security configuration (currently unused in logic).
- `_config` — A reference to the global configuration (currently unused in logic).

**Returns:**
A `Result<String>` containing the formatted output on success, or an error message if the tool execution fails or reports an error state.

**Example:**
```rs
let result = tool.execute(args.to_json(), &security, &config).await?;
println!("{}", result);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [McpTool](McpTool.md)
- [qualified_name](qualified_name.md)
- [description](description.md)
- [schema](schema.md)
<!-- OMEN:SEE_ALSO:END -->
