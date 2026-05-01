use crate::agent::tools::{FileReadTool, ReadTracker, Tool};
use crate::config::Config;
use std::sync::Arc;

fn test_file_path(name: &str) -> std::path::PathBuf {
    let dir = std::env::current_dir()
        .unwrap()
        .join("target")
        .join("read_file_tests");
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

#[tokio::test]
async fn read_file_delta_reports_changes_since_last_seen_version() {
    let path = test_file_path(&format!("delta_{}.txt", uuid::Uuid::new_v4()));
    std::fs::write(&path, "one\ntwo\nthree\n").unwrap();

    let tool = FileReadTool {
        tracker: Arc::new(parking_lot::Mutex::new(ReadTracker::new())),
    };
    let cfg = Config::default();
    let sid = format!("session-{}", uuid::Uuid::new_v4());
    let path_str = path.to_string_lossy().to_string();

    let _ = tool
        .execute(
            serde_json::json!({
                "path": path_str,
                "__omen_session_id": sid,
                "view": "raw"
            }),
            &cfg.security,
            &cfg,
        )
        .await
        .unwrap();

    std::fs::write(&path, "one\ntwo changed\nthree\nfour\n").unwrap();

    let out = tool
        .execute(
            serde_json::json!({
                "path": path.to_string_lossy().to_string(),
                "__omen_session_id": sid,
                "view": "delta"
            }),
            &cfg.security,
            &cfg,
        )
        .await
        .unwrap();

    assert!(out.contains("File delta:"));
    assert!(out.contains("Changed region:"));
    assert!(out.contains("Previous:"));
    assert!(out.contains("Current:"));
}

#[tokio::test]
async fn read_file_delta_reports_unchanged_when_basis_matches_current_content() {
    let path = test_file_path(&format!("delta_same_{}.txt", uuid::Uuid::new_v4()));
    std::fs::write(&path, "same\ncontent\n").unwrap();

    let tool = FileReadTool {
        tracker: Arc::new(parking_lot::Mutex::new(ReadTracker::new())),
    };
    let cfg = Config::default();
    let sid = format!("session-{}", uuid::Uuid::new_v4());

    let _ = tool
        .execute(
            serde_json::json!({
                "path": path.to_string_lossy().to_string(),
                "__omen_session_id": sid,
                "view": "raw"
            }),
            &cfg.security,
            &cfg,
        )
        .await
        .unwrap();

    let out = tool
        .execute(
            serde_json::json!({
                "path": path.to_string_lossy().to_string(),
                "__omen_session_id": sid,
                "view": "delta"
            }),
            &cfg.security,
            &cfg,
        )
        .await
        .unwrap();

    assert!(out.contains("File delta:"));
    assert!(out.contains("Status: unchanged since last seen version."));
}

#[tokio::test]
async fn read_file_delta_falls_back_to_raw_when_no_basis_in_safe_mode() {
    let path = test_file_path(&format!("delta_safe_{}.txt", uuid::Uuid::new_v4()));
    std::fs::write(&path, "alpha\nbeta\n").unwrap();

    let tool = FileReadTool {
        tracker: Arc::new(parking_lot::Mutex::new(ReadTracker::new())),
    };
    let cfg = Config::default();

    let out = tool
        .execute(
            serde_json::json!({
                "path": path.to_string_lossy().to_string(),
                "__omen_session_id": format!("session-{}", uuid::Uuid::new_v4()),
                "view": "delta"
            }),
            &cfg.security,
            &cfg,
        )
        .await
        .unwrap();

    assert!(out.contains("alpha"));
    assert!(!out.contains("File delta:"));
}

#[tokio::test]
async fn read_file_hybrid_includes_map_and_exact_snippets() {
    let path = test_file_path(&format!("hybrid_{}.rs", uuid::Uuid::new_v4()));
    std::fs::write(
        &path,
        "pub fn helper() {\n    println!(\"hello\");\n}\n\npub fn other() {}\n",
    )
    .unwrap();

    let tool = FileReadTool {
        tracker: Arc::new(parking_lot::Mutex::new(ReadTracker::new())),
    };
    let cfg = Config::default();

    let out = tool
        .execute(
            serde_json::json!({
                "path": path.to_string_lossy().to_string(),
                "__omen_session_id": format!("session-{}", uuid::Uuid::new_v4()),
                "view": "hybrid",
                "query": "helper"
            }),
            &cfg.security,
            &cfg,
        )
        .await
        .unwrap();

    assert!(out.contains("File map:"));
    assert!(out.contains("Symbols:"));
    assert!(out.contains("--- exact snippets ---"));
    assert!(out.contains("helper"));
}
