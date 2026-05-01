use super::*;
use crate::config::{Config, SecurityConfig};
use async_trait::async_trait;

struct DummyTool;

#[async_trait]
impl Tool for DummyTool {
    fn name(&self) -> &str {
        "dummy_mcp"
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
fn mcp_tools_are_included_in_get_schemas() {
    let reg = ToolRegistry::new(
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        None,
        Arc::new(parking_lot::Mutex::new(None)),
        None,
    );

    reg.set_mcp_tools(vec![Arc::new(DummyTool)]);

    let schemas = reg.get_schemas();
    let found = schemas.iter().any(|s| {
        s.get("function")
            .and_then(|f| f.get("name"))
            .and_then(|n| n.as_str())
            == Some("dummy_mcp")
    });
    assert!(found);
}

#[tokio::test]
async fn mcp_tools_are_callable_via_registry_call() {
    let reg = ToolRegistry::new(
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        None,
        Arc::new(parking_lot::Mutex::new(None)),
        None,
    );

    reg.set_mcp_tools(vec![Arc::new(DummyTool)]);

    let (out, _elapsed) = reg
        .call(
            ToolCall {
                name: "dummy_mcp".to_string(),
                arguments: serde_json::json!({}),
                id: "tc".to_string(),
            },
            &crate::config::SecurityConfig {
                allowed_commands: Vec::new(),
                require_confirmation: false,
                restrict_to_cwd: false,
                session_allowed_commands: Vec::new(),
                session_allowed_tools: Vec::new(),
                session_allow_unsafe_selfmod: false,
                max_steps: 50,
            },
            &crate::config::Config::default(),
        )
        .await;
    assert_eq!(out, "ok");
}

#[tokio::test]
async fn unknown_tool_returns_unknown_message() {
    let reg = ToolRegistry::new(
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        None,
        Arc::new(parking_lot::Mutex::new(None)),
        None,
    );

    let (out, _elapsed) = reg
        .call(
            ToolCall {
                name: "definitely_unknown_tool".to_string(),
                arguments: serde_json::json!({}),
                id: "tc".to_string(),
            },
            &crate::config::SecurityConfig {
                allowed_commands: Vec::new(),
                require_confirmation: false,
                restrict_to_cwd: false,
                session_allowed_commands: Vec::new(),
                session_allowed_tools: Vec::new(),
                session_allow_unsafe_selfmod: false,
                max_steps: 50,
            },
            &crate::config::Config::default(),
        )
        .await;
    assert!(out.contains("Unknown tool"));
}
