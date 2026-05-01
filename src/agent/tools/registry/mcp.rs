use super::Tool;
use std::sync::Arc;

pub fn set_tools(cat: &crate::agent::tool_mcp_catalog::McpToolCatalog, tools: Vec<Arc<dyn Tool>>) {
    cat.set_tools(tools);
}

pub fn current_version(cat: &crate::agent::tool_mcp_catalog::McpToolCatalog) -> usize {
    cat.current_version()
}

pub fn descriptions(cat: &crate::agent::tool_mcp_catalog::McpToolCatalog) -> String {
    cat.descriptions()
}
