use crate::agent::session::Session;
use crate::agent::tools::ToolCall;
use crate::app_core::{scp_inventory, selfmod_inventory};
use crate::config::Config;
use std::sync::Arc;
use tokio::sync::Mutex as TokioMutex;

#[derive(serde::Deserialize)]
struct PlannedChange {
    path: String,
}

pub async fn after_tool_call(
    tool_call: &ToolCall,
    result: &str,
    elapsed_ms: u64,
    session_id: Option<&str>,
    session: Option<&Arc<TokioMutex<Session>>>,
    config: &Config,
) {
    if tool_call.name == "scp_build" && !result.starts_with("Error: ") {
        if let Some((hash, path, items)) = scp_inventory::parse_scp_build_output(result) {
            let now = chrono::Utc::now().to_rfc3339();
            let representation = tool_call
                .arguments
                .get("representation")
                .and_then(|v| v.as_str())
                .unwrap_or("code")
                .to_string();
            let artifact = scp_inventory::ScpArtifact {
                hash,
                representation,
                output_path: path.unwrap_or_default(),
                generated_at_rfc3339: now,
                item_count: items.unwrap_or(0),
                total_tokens_est: None,
                source: "tool_call".to_string(),
            };
            let _ = scp_inventory::upsert_artifact_from_config(config, &artifact).await;
        }
    }

    if session_id.is_none() || result.starts_with("Error: ") {
        return;
    }
    let Some(session) = session else { return };

    // ADR0009: file activity tracking across compaction boundaries.
    // ADR0018 §5: also record into seen-set for delta-aware reread tracking.
    if tool_call.name == "read_file" {
        if let Some(path) = tool_call.arguments.get("path").and_then(|v| v.as_str()) {
            let mut guard = session.lock().await;
            guard.record_file_read(path);
            guard.record_seen_file(path, result);
        }
        return;
    }

    if tool_call.name == "selfmod_apply" {
        let Some(plan_id) = tool_call.arguments.get("plan_id").and_then(|v| v.as_str()) else {
            return;
        };
        let Ok(plan) = selfmod_inventory::get_plan_from_config(config, plan_id).await else {
            return;
        };
        let Some(plan) = plan else { return };
        let Ok(changes) = serde_json::from_str::<Vec<PlannedChange>>(&plan.changes_json) else {
            return;
        };
        let mut guard = session.lock().await;
        for c in changes {
            guard.record_file_modified(&c.path);
        }
        return;
    }

    let _ = elapsed_ms;
}
