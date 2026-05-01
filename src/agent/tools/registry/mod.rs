use super::{ReadTracker, Tool, ToolCall};
use crate::agent::plan::SharedPlan;
use std::path::PathBuf;
use std::sync::atomic::AtomicUsize;
use std::sync::Arc;

mod construction;
mod dispatch;
mod mcp;
mod schemas;

pub struct ToolRegistry {
    pub tools: Vec<Box<dyn Tool>>,
    /// Pre-serialized tool descriptions for the system prompt; computed once at construction.
    pub cached_descriptions: String,
    pub read_tracker: Arc<parking_lot::Mutex<ReadTracker>>,
    pub mcp: crate::agent::tool_mcp_catalog::McpToolCatalog,
}

impl ToolRegistry {
    pub fn new(
        context_tokens: Arc<AtomicUsize>,
        seen_artifact_count: Arc<AtomicUsize>,
        plugins_dir: Option<PathBuf>,
        plan: SharedPlan,
        event_bus: Option<Arc<crate::app_core::bus::EventBus>>,
    ) -> Self {
        let tracker = Arc::new(parking_lot::Mutex::new(ReadTracker::new()));
        let tools = construction::build_tools(
            tracker.clone(),
            context_tokens,
            seen_artifact_count,
            plugins_dir,
            plan,
            event_bus,
        );
        let cached_descriptions = construction::cached_descriptions(&tools);
        Self {
            tools,
            cached_descriptions,
            read_tracker: tracker,
            mcp: crate::agent::tool_mcp_catalog::McpToolCatalog::new(),
        }
    }

    /// Replace the set of registered MCP tools. Called whenever an MCP server connects or disconnects.
    pub fn set_mcp_tools(&self, tools: Vec<Arc<dyn Tool>>) {
        mcp::set_tools(&self.mcp, tools);
    }

    pub fn current_mcp_version(&self) -> usize {
        mcp::current_version(&self.mcp)
    }

    pub fn mcp_descriptions(&self) -> String {
        mcp::descriptions(&self.mcp)
    }

    pub async fn call(
        &self,
        call: ToolCall,
        security: &crate::config::SecurityConfig,
        config: &crate::config::Config,
    ) -> (String, std::time::Duration) {
        dispatch::call(self, call, security, config).await
    }

    pub fn get_schemas(&self) -> Vec<serde_json::Value> {
        schemas::get_schemas(self)
    }
}

#[cfg(test)]
#[path = "../registry_tests/mod.rs"]
mod tests;
