use super::{ToolCall, ToolRegistry};
use std::time::Instant;

pub async fn call(
    reg: &ToolRegistry,
    call: ToolCall,
    security: &crate::config::SecurityConfig,
    config: &crate::config::Config,
) -> (String, std::time::Duration) {
    let start = Instant::now();
    for tool in &reg.tools {
        if tool.name() == call.name {
            let result = match tool.execute(call.arguments, security, config).await {
                Ok(res) => res,
                Err(e) => format!("Error: {}", e),
            };
            return (result, start.elapsed());
        }
    }
    // Check dynamically registered MCP tools — clone Arc out before awaiting
    let mcp_tool = reg
        .mcp
        .snapshot()
        .into_iter()
        .find(|t| t.name() == call.name);
    if let Some(tool) = mcp_tool {
        let result = match tool.execute(call.arguments, security, config).await {
            Ok(res) => res,
            Err(e) => format!("Error: {}", e),
        };
        return (result, start.elapsed());
    }
    (format!("Unknown tool: {}", call.name), start.elapsed())
}
