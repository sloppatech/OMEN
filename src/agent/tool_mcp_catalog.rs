use crate::agent::tools::Tool;
use std::sync::Arc;

#[derive(Clone, Default)]
pub struct McpToolCatalog {
    tools: Arc<parking_lot::RwLock<Vec<Arc<dyn Tool>>>>,
    version: Arc<std::sync::atomic::AtomicUsize>,
}

impl McpToolCatalog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_tools(&self, tools: Vec<Arc<dyn Tool>>) {
        *self.tools.write() = tools;
        self.version
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }

    pub fn current_version(&self) -> usize {
        self.version.load(std::sync::atomic::Ordering::SeqCst)
    }

    pub fn descriptions(&self) -> String {
        self.tools
            .read()
            .iter()
            .map(|t| format!("- {}: {}", t.name(), t.description()))
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn snapshot(&self) -> Vec<Arc<dyn Tool>> {
        self.tools.read().clone()
    }
}

#[cfg(test)]
#[path = "tool_mcp_catalog_tests/mod.rs"]
mod tests;
