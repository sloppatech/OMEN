use crate::agent::tools::{ContextExplainTool, ScpListTool, Tool};
use crate::config::{Config, SecurityConfig};

fn permissive_security() -> SecurityConfig {
    let mut sec = Config::default().security;
    sec.restrict_to_cwd = false;
    sec
}

#[tokio::test]
async fn scp_list_prefers_db_inventory_when_present() {
    let tmp_db = std::env::temp_dir().join(format!("omen_scp_list_{}.db", uuid::Uuid::new_v4()));
    let out_dir = std::env::temp_dir().join(format!("omen_scp_out_{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&out_dir).unwrap();

    let mut cfg = Config::default();
    cfg.storage.backend = crate::config::StorageBackend::Sqlite;
    cfg.storage.sqlite.path = Some(tmp_db.to_string_lossy().to_string());
    cfg.context_pipeline.output_dir = out_dir.to_string_lossy().to_string();

    crate::app_core::scp_inventory::sqlite_upsert_artifact(
        &tmp_db,
        &crate::app_core::scp_inventory::ScpArtifact {
            hash: "h".to_string(),
            representation: "code".to_string(),
            output_path: out_dir.join("h.json").to_string_lossy().to_string(),
            generated_at_rfc3339: chrono::Utc::now().to_rfc3339(),
            item_count: 2,
            total_tokens_est: None,
            source: "tool_call".to_string(),
        },
    )
    .unwrap();

    let tool = ScpListTool;
    let sec = permissive_security();
    let out = tool
        .execute(serde_json::json!({ "max": 10 }), &sec, &cfg)
        .await
        .unwrap();
    assert!(out.starts_with("SCP list (db):"));
    assert!(out.contains("h"));
}

#[tokio::test]
async fn context_explain_prefers_db_last_scp_when_present() {
    let tmp_db = std::env::temp_dir().join(format!("omen_ctx_explain_{}.db", uuid::Uuid::new_v4()));
    let out_dir = std::env::temp_dir().join(format!("omen_scp_out_{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&out_dir).unwrap();

    let mut cfg = Config::default();
    cfg.storage.backend = crate::config::StorageBackend::Sqlite;
    cfg.storage.sqlite.path = Some(tmp_db.to_string_lossy().to_string());
    cfg.context_pipeline.output_dir = out_dir.to_string_lossy().to_string();

    crate::app_core::scp_inventory::sqlite_set_session_last_scp(
        &tmp_db,
        &crate::app_core::scp_inventory::SessionLastScp {
            session_id: "s".to_string(),
            scp_hash: "h".to_string(),
            updated_at_rfc3339: chrono::Utc::now().to_rfc3339(),
            representation: "code".to_string(),
            file_count: 1,
            supplement_blocks: 0,
            plan_json: serde_json::json!({
                "version": 1,
                "scp_hash": "h",
                "supplements": [],
                "items": [{ "path": "src/main.rs", "score": 1, "reasons": ["seed_file"] }]
            })
            .to_string(),
        },
    )
    .unwrap();

    let tool = ContextExplainTool;
    let sec = permissive_security();
    let out = tool
        .execute(
            serde_json::json!({ "session_id": "s", "max_lines": 80 }),
            &sec,
            &cfg,
        )
        .await
        .unwrap();
    assert!(out.contains("Session: s"));
    assert!(out.contains("Last SCP: h"));
    assert!(out.contains("src/main.rs"));
}
