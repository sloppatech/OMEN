use super::ToolRegistry;

pub fn get_schemas(reg: &ToolRegistry) -> Vec<serde_json::Value> {
    let mut schemas: Vec<serde_json::Value> = reg
        .tools
        .iter()
        .map(|t| {
            serde_json::json!({
                "type": "function",
                "function": {
                    "name": t.name(),
                    "description": t.description(),
                    "parameters": t.schema()
                }
            })
        })
        .collect();
    let mcp_snapshot = reg.mcp.snapshot();
    for t in mcp_snapshot.iter() {
        schemas.push(serde_json::json!({
            "type": "function",
            "function": {
                "name": t.name(),
                "description": t.description(),
                "parameters": t.schema()
            }
        }));
    }
    schemas
}
