use crate::agent::tools::{ContextExplainTool, Tool};
use crate::config::Config;

#[tokio::test]
async fn context_explain_prefers_session_pointer_when_present() {
    let out_dir = std::env::temp_dir().join(format!("omen_ctx_explain_{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&out_dir).unwrap();

    let sid = "session-123";
    let hash = "deadbeef";

    // Create a deterministic plan file.
    let plan_path = out_dir.join(format!("{}.plan.json", hash));
    let plan_json = serde_json::json!({
        "version": 1,
        "generated_at": "2026-04-08T00:00:00Z",
        "scp_hash": hash,
        "query": "why is foo broken",
        "representation": "code",
        "items": [{
            "path": "src/lib.rs",
            "score": 42,
            "reasons": ["matched symbol: foo"]
        }]
    });
    std::fs::write(
        &plan_path,
        serde_json::to_string_pretty(&plan_json).unwrap(),
    )
    .unwrap();

    // Create the per-session pointer file that the context pipeline writes.
    let last_path = out_dir.join(".omen_last_scp_session-123.json");
    let last_json = serde_json::json!({
        "version": 1,
        "updated_at": "2026-04-08T00:00:00Z",
        "session_id": sid,
        "scp_hash": hash,
        "representation": "code",
        "file_count": 1,
        "plan_path": plan_path.to_string_lossy()
    });
    std::fs::write(
        &last_path,
        serde_json::to_string_pretty(&last_json).unwrap(),
    )
    .unwrap();

    let mut cfg = Config::default();
    cfg.context_pipeline.output_dir = out_dir.to_string_lossy().to_string();

    let tool = ContextExplainTool;
    let out = tool
        .execute(
            serde_json::json!({
                "__omen_session_id": sid,
                "max_lines": 120
            }),
            &cfg.security,
            &cfg,
        )
        .await
        .unwrap();

    assert!(out.contains("Session: session-123"));
    assert!(out.contains("Last SCP: deadbeef"));
    assert!(out.contains("- src/lib.rs (score 42)"));
    assert!(out.contains("matched symbol: foo"));
}

#[tokio::test]
async fn context_explain_includes_latest_prompt_assembly_snapshot() {
    let out_dir = std::env::temp_dir().join(format!(
        "omen_ctx_explain_assembly_{}",
        uuid::Uuid::new_v4()
    ));
    std::fs::create_dir_all(&out_dir).unwrap();

    let sid = format!("session-{}", uuid::Uuid::new_v4());
    crate::app_core::prompt_assembly::record_last_assembly(
        &sid,
        crate::app_core::prompt_assembly::AssemblyPlanSnapshot {
            profile: "debugging".to_string(),
            total_tokens: 256,
            included_count: 2,
            dropped_count: 1,
            included: vec![crate::app_core::prompt_assembly::AssemblyArtifactSnapshot {
                kind: "shell_summary".to_string(),
                source: "tool:execute_command".to_string(),
                compression_mode: "map".to_string(),
                token_estimate: 64,
                provenance: "test".to_string(),
                basis_hash: None,
                delta_from: None,
            }],
            dropped: vec![
                crate::app_core::prompt_assembly::DroppedAssemblyArtifactSnapshot {
                    artifact: crate::app_core::prompt_assembly::AssemblyArtifactSnapshot {
                        kind: "raw_file".to_string(),
                        source: "src/main.rs".to_string(),
                        compression_mode: "raw".to_string(),
                        token_estimate: 512,
                        provenance: "test".to_string(),
                        basis_hash: None,
                        delta_from: None,
                    },
                    reason: "budget".to_string(),
                },
            ],
        },
    );

    let mut cfg = Config::default();
    cfg.context_pipeline.output_dir = out_dir.to_string_lossy().to_string();

    let tool = ContextExplainTool;
    let out = tool
        .execute(
            serde_json::json!({
                "__omen_session_id": sid,
                "max_lines": 80
            }),
            &cfg.security,
            &cfg,
        )
        .await
        .unwrap();

    assert!(out.contains("Prompt assembly:"));
    assert!(out.contains("Profile: debugging"));
    assert!(out.contains("Included artifacts:"));
    assert!(out.contains("Dropped artifacts:"));
}
