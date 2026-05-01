use super::*;

fn permissive_security() -> SecurityConfig {
    SecurityConfig {
        allowed_commands: vec!["ls".into(), "python3".into(), "cargo test".into()],
        require_confirmation: false,
        restrict_to_cwd: false,
        session_allowed_commands: Vec::new(),
        session_allowed_tools: Vec::new(),
        session_allow_unsafe_selfmod: false,
        max_steps: 50,
    }
}

fn tmp_sqlite_config(db_path: &std::path::Path) -> Config {
    let mut cfg = Config::default();
    cfg.storage.backend = crate::config::StorageBackend::Sqlite;
    cfg.storage.sqlite.path = Some(db_path.to_string_lossy().to_string());
    cfg
}

#[tokio::test]
async fn selfmod_plan_creates_plan_record() {
    let tmp_db =
        std::env::temp_dir().join(format!("omen_selfmod_plan_{}.db", uuid::Uuid::new_v4()));
    let cfg = tmp_sqlite_config(&tmp_db);
    let sec = permissive_security();
    let dir = std::env::temp_dir().join(format!("omen_selfmod_plan_dir_{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let file_path = dir.join("x.txt");
    let file_path_str = file_path.to_string_lossy().to_string();
    std::fs::write(&file_path, "old").unwrap();

    let tool = SelfModPlanTool;
    let out = tool
        .execute(
            serde_json::json!({
                "intent": { "what": "change", "why": "test", "risks": "low" },
                "changes": [{ "path": file_path_str, "new_content": "new" }],
                "impact": { "max_depth": 0, "max_nodes": 10 }
            }),
            &sec,
            &cfg,
        )
        .await
        .unwrap();
    assert!(out.contains("Selfmod plan created:"));
    let plan_id = out
        .lines()
        .find_map(|l| l.strip_prefix("plan_id: "))
        .map(str::trim)
        .expect("missing direct plan_id line");
    assert!(
        uuid::Uuid::parse_str(plan_id).is_ok(),
        "plan_id line should contain only a UUID: {}",
        plan_id
    );
    let apply_args = out
        .lines()
        .find_map(|l| l.strip_prefix("selfmod_apply_args: "))
        .expect("missing selfmod_apply_args line");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(apply_args).unwrap(),
        serde_json::json!({ "plan_id": plan_id })
    );
}

#[tokio::test]
async fn selfmod_plan_allows_new_file_under_missing_parent() {
    let tmp_db = std::env::temp_dir().join(format!(
        "omen_selfmod_plan_missing_parent_{}.db",
        uuid::Uuid::new_v4()
    ));
    let cfg = tmp_sqlite_config(&tmp_db);
    let sec = permissive_security();
    let dir = std::env::temp_dir().join(format!(
        "omen_selfmod_plan_missing_parent_dir_{}",
        uuid::Uuid::new_v4()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let file_path = dir.join("new_parent").join("x.rs");
    let file_path_str = file_path.to_string_lossy().to_string();

    let out = SelfModPlanTool
        .execute(
            serde_json::json!({
                "intent": { "what": "create nested file", "why": "test", "risks": "low" },
                "changes": [{ "path": file_path_str, "new_content": "pub fn x() {}\n" }],
                "impact": { "max_depth": 0, "max_nodes": 10 }
            }),
            &sec,
            &cfg,
        )
        .await
        .unwrap();
    assert!(out.contains("Selfmod plan created:"));
}

#[test]
fn apply_unified_diff_tolerates_whitespace_in_context_and_deletions() {
    // Model generates context/deletion lines with trailing spaces — should still apply.
    let old = "fn foo() {\n    let x = 1;\n    let y = 2;\n}\n";
    let diff = "@@ -1,4 +1,4 @@\n fn foo() {  \n-    let x = 1;  \n+    let x = 99;\n     let y = 2;\n }\n";
    let result = apply_unified_diff("test.rs", old, diff).unwrap();
    assert_eq!(result, "fn foo() {\n    let x = 99;\n    let y = 2;\n}\n");
}

#[test]
fn apply_unified_diff_tolerates_offset() {
    // Diff says hunk starts at line 1, but actual matching content is at line 3.
    // Fuzzy search should find it and apply correctly.
    let old = "preamble\nextra\nalpha\nbeta\ngamma\n";
    let diff = "@@ -1,3 +1,3 @@\n alpha\n beta\n-gamma\n+delta\n";
    let result = apply_unified_diff("test.txt", old, diff).unwrap();
    assert_eq!(result, "preamble\nextra\nalpha\nbeta\ndelta\n");
}

#[tokio::test]
async fn selfmod_plan_accepts_unified_diff_instead_of_full_content() {
    let tmp_db = std::env::temp_dir().join(format!(
        "omen_selfmod_plan_diff_{}.db",
        uuid::Uuid::new_v4()
    ));
    let cfg = tmp_sqlite_config(&tmp_db);
    let sec = permissive_security();

    let dir = std::env::temp_dir().join(format!(
        "omen_selfmod_plan_diff_dir_{}",
        uuid::Uuid::new_v4()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let file_path = dir.join("x.txt");
    let file_path_str = file_path.to_string_lossy().to_string();
    std::fs::write(&file_path, "alpha\nbeta\ngamma\n").unwrap();

    let old = std::fs::read_to_string(&file_path).unwrap();
    let new = "alpha\nbeta\ndelta\n".to_string();
    let diff = selfmod_unified_diff_text(&file_path_str, &old, &new, 3);

    let tool = SelfModPlanTool;
    let out = tool
        .execute(
            serde_json::json!({
                "intent": { "what": "diff change", "why": "test", "risks": "low" },
                "changes": [{ "path": file_path_str, "unified_diff": diff }],
                "impact": { "max_depth": 0, "max_nodes": 10 }
            }),
            &sec,
            &cfg,
        )
        .await
        .unwrap();
    assert!(out.contains("Selfmod plan created:"));
}

#[tokio::test]
async fn selfmod_plan_prefers_unified_diff_over_new_content_when_both_present() {
    let tmp_db = std::env::temp_dir().join(format!(
        "omen_selfmod_plan_both_{}.db",
        uuid::Uuid::new_v4()
    ));
    let cfg = tmp_sqlite_config(&tmp_db);
    let sec = permissive_security();

    let dir = std::env::temp_dir().join(format!(
        "omen_selfmod_plan_both_dir_{}",
        uuid::Uuid::new_v4()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let file_path = dir.join("x.txt");
    let file_path_str = file_path.to_string_lossy().to_string();
    std::fs::write(&file_path, "alpha\nbeta\ngamma\n").unwrap();

    let old = std::fs::read_to_string(&file_path).unwrap();
    let new = "alpha\nbeta\ndelta\n".to_string();
    let diff = selfmod_unified_diff_text(&file_path_str, &old, &new, 3);

    let tool = SelfModPlanTool;
    let out = tool
        .execute(
            serde_json::json!({
                "intent": { "what": "prefer diff", "why": "test", "risks": "low" },
                "changes": [{
                    "path": file_path_str,
                    "new_content": "SNIPPET ONLY",
                    "unified_diff": diff
                }],
                "impact": { "max_depth": 0, "max_nodes": 10 }
            }),
            &sec,
            &cfg,
        )
        .await
        .unwrap();
    let plan_id = out
        .lines()
        .find_map(|l| {
            l.strip_prefix("Selfmod plan created: ")
                .map(|s| s.trim().to_string())
        })
        .expect("missing plan_id in output");

    let plan = crate::app_core::selfmod_inventory::get_plan_from_config(&cfg, &plan_id)
        .await
        .unwrap()
        .expect("plan not found");
    let changes: serde_json::Value = serde_json::from_str(&plan.changes_json).unwrap();
    let new_content = changes
        .as_array()
        .and_then(|a| a.get(0))
        .and_then(|c| c.get("new_content"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    assert_eq!(new_content, "alpha\nbeta\ndelta\n");
}

#[tokio::test]
async fn selfmod_plan_errors_if_unified_diff_invalid_even_if_new_content_present() {
    let tmp_db = std::env::temp_dir().join(format!(
        "omen_selfmod_plan_both_invalid_{}.db",
        uuid::Uuid::new_v4()
    ));
    let cfg = tmp_sqlite_config(&tmp_db);
    let sec = permissive_security();

    let dir = std::env::temp_dir().join(format!(
        "omen_selfmod_plan_both_invalid_dir_{}",
        uuid::Uuid::new_v4()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let file_path = dir.join("x.txt");
    let file_path_str = file_path.to_string_lossy().to_string();
    std::fs::write(&file_path, "alpha\nbeta\ngamma\n").unwrap();

    // Diff attempts to delete a non-matching line; should error.
    let bad_diff = "@@ -1,3 +1,3 @@\n alpha\n-OMEGA\n+delta\n gamma\n";

    let tool = SelfModPlanTool;
    let err = tool
        .execute(
            serde_json::json!({
                "intent": { "what": "bad diff", "why": "test", "risks": "low" },
                "changes": [{
                    "path": file_path_str,
                    "new_content": "alpha\nbeta\ndelta\n",
                    "unified_diff": bad_diff
                }],
                "impact": { "max_depth": 0, "max_nodes": 10 }
            }),
            &sec,
            &cfg,
        )
        .await
        .unwrap_err();
    assert!(err.to_string().contains("delete mismatch"));
}

#[tokio::test]
async fn selfmod_plan_rejects_noop_change() {
    let tmp_db = std::env::temp_dir().join(format!(
        "omen_selfmod_plan_noop_{}.db",
        uuid::Uuid::new_v4()
    ));
    let dir = std::env::temp_dir().join(format!(
        "omen_selfmod_plan_noop_dir_{}",
        uuid::Uuid::new_v4()
    ));
    std::fs::create_dir_all(&dir).unwrap();

    let path = dir.join("noop.rs");
    std::fs::write(&path, "fn main() {}\n").unwrap();

    let cfg = tmp_sqlite_config(&tmp_db);
    let sec = permissive_security();

    let args = serde_json::json!({
        "intent": { "what": "noop", "why": "test", "risks": "none" },
        "changes": [
            { "path": path.to_string_lossy().to_string(), "new_content": "fn main() {}\n" }
        ]
    });
    let tool = super::SelfModPlanTool;
    let err = tool
        .execute(args, &sec, &cfg)
        .await
        .unwrap_err()
        .to_string();
    assert!(err.contains("no-op"), "unexpected error: {}", err);
}

#[tokio::test]
async fn selfmod_plan_rejects_unbalanced_rust_braces() {
    let tmp_db = std::env::temp_dir().join(format!(
        "omen_selfmod_plan_braces_{}.db",
        uuid::Uuid::new_v4()
    ));
    let dir = std::env::temp_dir().join(format!(
        "omen_selfmod_plan_braces_dir_{}",
        uuid::Uuid::new_v4()
    ));
    std::fs::create_dir_all(&dir).unwrap();

    let path = dir.join("braces.rs");
    std::fs::write(&path, "fn main() { let x = 1; }\n").unwrap();

    let cfg = tmp_sqlite_config(&tmp_db);
    let sec = permissive_security();

    let args = serde_json::json!({
        "intent": { "what": "break braces", "why": "test", "risks": "none" },
        "changes": [
            { "path": path.to_string_lossy().to_string(), "new_content": "fn main() { let x = 1;\n" }
        ]
    });
    let tool = super::SelfModPlanTool;
    let err = tool
        .execute(args, &sec, &cfg)
        .await
        .unwrap_err()
        .to_string();
    assert!(
        err.contains("unbalanced") || err.contains("Unbalanced"),
        "unexpected error: {}",
        err
    );
}
