use super::*;
use crate::config::{Config, SecurityConfig};
use async_trait::async_trait;

struct DummyTool(&'static str);

#[async_trait]
impl Tool for DummyTool {
    fn name(&self) -> &str {
        self.0
    }
    fn description(&self) -> &str {
        "dummy"
    }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({ "type": "object", "properties": {} })
    }
    async fn execute(
        &self,
        _args: serde_json::Value,
        _security: &SecurityConfig,
        _config: &Config,
    ) -> anyhow::Result<String> {
        Ok("ok".to_string())
    }
}

#[test]
fn set_tools_increments_version_and_updates_snapshot() {
    let cat = McpToolCatalog::new();
    let v0 = cat.current_version();
    cat.set_tools(vec![Arc::new(DummyTool("t1"))]);
    let v1 = cat.current_version();
    assert!(v1 > v0);
    let snap = cat.snapshot();
    assert_eq!(snap.len(), 1);
    assert_eq!(snap[0].name(), "t1");
}

#[test]
fn descriptions_include_all_tools() {
    let cat = McpToolCatalog::new();
    cat.set_tools(vec![Arc::new(DummyTool("a")), Arc::new(DummyTool("b"))]);
    let d = cat.descriptions();
    assert!(d.contains("- a:"));
    assert!(d.contains("- b:"));
}
