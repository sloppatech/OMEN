## call

**Syntax:**
```rs
pub async fn call(
    &self,
    call: ToolCall,
    security: &crate::config::SecurityConfig,
    config: &crate::config::Config,
) -> (String, std::time::Duration)
```

**Description:**
Executes a tool call asynchronously by delegating to the `dispatch` module, enforcing configured security policies. It returns the execution result and the total duration taken.

**Parameters:**
- `call` — The `ToolCall` instance containing the request details to be executed.
- `security` — A reference to the `SecurityConfig` defining access control and safety rules for the operation.
- `config` — A reference to the global `Config` providing operational parameters for the tool execution.

**Returns:**
A tuple containing:
1. The result of the tool invocation as a `String`.
2. The elapsed time (`Duration`) from the start to the completion of the call.

**Example:**
```rs
let (result, duration) = agent.call(tool_request, &security_cfg, &app_cfg).await;
println!("Result: {}, Duration: {:?}", result, duration);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ToolRegistry](ToolRegistry.md)
- [new](new.md)
- [set_mcp_tools](set_mcp_tools.md)
- [current_mcp_version](current_mcp_version.md)
- [mcp_descriptions](mcp_descriptions.md)
- [get_schemas](get_schemas.md)
<!-- OMEN:SEE_ALSO:END -->
