## call

**Syntax:**
```rs
pub async fn call(
    reg: &ToolRegistry,
    call: ToolCall,
    security: &SecurityConfig,
    config: &Config,
) -> (String, std::time::Duration);
```

**Description:**
Executes a tool identified by name within the provided registry. It first searches statically registered tools, then falls back to dynamically registered MCP tools, returning the result and execution duration. If no matching tool is found, it returns an "Unknown tool" error message.

**Parameters:**
- `reg` — The `ToolRegistry` containing both static and dynamic (MCP) tools available for dispatch.
- `call` — A `ToolCall` struct specifying the target tool name and its arguments.
- `security` — A reference to the `SecurityConfig` used during tool execution validation.
- `config` — A reference to the global `Config` providing context for tool operation.

**Returns:**
A tuple containing:
1. `String`: The result of the tool execution, an error message if execution failed, or "Unknown tool" if not found.
2. `std::time::Duration`: The total time elapsed from the start of the function call to completion.

**Example:**
```rs
// Dispatch a tool named 'get_weather' and capture result and duration
let (output, duration) = call(&registry, my_call, &security_cfg, &global_config).await;

if output.starts_with("Error:") || output.contains("Unknown") {
    eprintln!("Tool invocation failed: {}", output);
} else {
    println!("Result in {}ms", duration.as_millis());
}
```
