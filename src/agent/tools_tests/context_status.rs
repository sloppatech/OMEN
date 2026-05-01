use crate::agent::tools::{ContextStatusTool, Tool};
use crate::config::Config;
use std::sync::atomic::AtomicUsize;
use std::sync::Arc;

#[tokio::test]
async fn context_status_reports_latest_prompt_assembly_snapshot() {
    let sid = format!("session-{}", uuid::Uuid::new_v4());
    crate::app_core::prompt_assembly::record_last_assembly(
        &sid,
        crate::app_core::prompt_assembly::AssemblyPlanSnapshot {
            profile: "planning".to_string(),
            total_tokens: 512,
            included_count: 3,
            dropped_count: 1,
            included: Vec::new(),
            dropped: Vec::new(),
        },
    );

    let tool = ContextStatusTool {
        tokens_used: Arc::new(AtomicUsize::new(400)),
        seen_artifact_count: Arc::new(AtomicUsize::new(7)),
    };
    let out = tool
        .execute(
            serde_json::json!({ "__omen_session_id": sid }),
            &Config::default().security,
            &Config::default(),
        )
        .await
        .unwrap();

    assert!(out.contains("Seen artifacts (dedup index): 7/200"));
    assert!(out.contains("Last assembly:"));
    assert!(out.contains("planning"));
    assert!(out.contains("512"));
}
