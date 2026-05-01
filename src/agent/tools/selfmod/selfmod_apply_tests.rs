mod selfmod_apply_tests {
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

    fn hash(content: &str) -> String {
        use sha2::Digest;
        let mut hasher = sha2::Sha256::new();
        hasher.update(content.as_bytes());
        format!("{:x}", hasher.finalize())
    }

    fn tmp_sqlite_config(db_path: &std::path::Path) -> Config {
        let mut cfg = Config::default();
        cfg.storage.backend = crate::config::StorageBackend::Sqlite;
        cfg.storage.sqlite.path = Some(db_path.to_string_lossy().to_string());
        cfg
    }

    fn git_init_repo(dir: &std::path::Path) {
        std::process::Command::new("git")
            .args(["init"])
            .current_dir(dir)
            .output()
            .unwrap();
        std::process::Command::new("git")
            .args(["config", "user.email", "omen@example.com"])
            .current_dir(dir)
            .output()
            .unwrap();
        std::process::Command::new("git")
            .args(["config", "user.name", "OMEN"])
            .current_dir(dir)
            .output()
            .unwrap();
    }

    async fn insert_plan(
        cfg: &Config,
        plan_id: &str,
        file_path: &str,
        old_content: &str,
        new_content: &str,
        fallback_cmd: &str,
    ) {
        crate::app_core::selfmod_inventory::init_from_config(cfg)
            .await
            .unwrap();
        let changes_json = serde_json::json!([{
            "path": file_path,
            "new_content": new_content,
            "old_hash": hash(old_content)
        }]);
        let validation_json = serde_json::json!({
            "targeted": [],
            "fallback": [fallback_cmd]
        });
        let plan = crate::app_core::selfmod_inventory::SelfModPlan {
            plan_id: plan_id.to_string(),
            session_id: "s".to_string(),
            created_at_rfc3339: chrono::Utc::now().to_rfc3339(),
            scp_hash: String::new(),
            intent_json: "{}".to_string(),
            changes_json: serde_json::to_string(&changes_json).unwrap(),
            impact_json: "[]".to_string(),
            validation_json: serde_json::to_string(&validation_json).unwrap(),
            status: "planned".to_string(),
            apply_json: "{}".to_string(),
        };
        crate::app_core::selfmod_inventory::insert_plan_from_config(cfg, &plan)
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn selfmod_apply_git_worktree_applies_on_success_and_cleans_up() {
        let tmp_db = std::env::temp_dir().join(format!("omen_selfmod_{}.db", uuid::Uuid::new_v4()));
        let cfg = tmp_sqlite_config(&tmp_db);
        let sec = permissive_security();

        let repo_dir =
            std::env::temp_dir().join(format!("omen_selfmod_repo_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&repo_dir).unwrap();
        git_init_repo(&repo_dir);

        let file_path = repo_dir.join("a.txt");
        let old_content = "old\n";
        std::fs::write(&file_path, old_content).unwrap();
        std::process::Command::new("git")
            .args(["add", "a.txt"])
            .current_dir(&repo_dir)
            .output()
            .unwrap();
        std::process::Command::new("git")
            .args(["commit", "-m", "init"])
            .current_dir(&repo_dir)
            .output()
            .unwrap();

        let new_content = "new\n";
        let plan_id = uuid::Uuid::new_v4().to_string();
        insert_plan(
            &cfg,
            &plan_id,
            file_path.to_string_lossy().as_ref(),
            old_content,
            new_content,
            r#"python3 -c "print('ok')""#,
        )
        .await;

        let plan = crate::app_core::selfmod_inventory::get_plan_from_config(&cfg, &plan_id)
            .await
            .unwrap()
            .unwrap();
        let changes: Vec<ChangeRecord> = serde_json::from_str(&plan.changes_json).unwrap();
        let out = apply_via_git_worktree_at(
            &repo_dir,
            &plan,
            &changes,
            &[],
            &[r#"python3 -c "print('ok')""#.to_string()],
            "full_only",
            false,
            &sec,
            &cfg,
        )
        .await
        .unwrap();

        assert!(out.contains("applied successfully"));
        let content_after = std::fs::read_to_string(&file_path).unwrap();
        assert_eq!(content_after, new_content);

        let expected_wt = repo_dir
            .join(".omen")
            .join("selfmod-worktrees")
            .join(&plan_id);
        assert!(!expected_wt.exists());
    }

    #[tokio::test]
    async fn selfmod_apply_git_worktree_keeps_worktree_on_failure_and_does_not_modify_main_repo() {
        let tmp_db = std::env::temp_dir().join(format!("omen_selfmod_{}.db", uuid::Uuid::new_v4()));
        let cfg = tmp_sqlite_config(&tmp_db);
        let sec = permissive_security();

        let repo_dir =
            std::env::temp_dir().join(format!("omen_selfmod_repo_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&repo_dir).unwrap();
        git_init_repo(&repo_dir);

        let file_path = repo_dir.join("a.txt");
        let old_content = "old\n";
        std::fs::write(&file_path, old_content).unwrap();
        std::process::Command::new("git")
            .args(["add", "a.txt"])
            .current_dir(&repo_dir)
            .output()
            .unwrap();
        std::process::Command::new("git")
            .args(["commit", "-m", "init"])
            .current_dir(&repo_dir)
            .output()
            .unwrap();

        let new_content = "new\n";
        let plan_id = uuid::Uuid::new_v4().to_string();
        insert_plan(
            &cfg,
            &plan_id,
            file_path.to_string_lossy().as_ref(),
            old_content,
            new_content,
            r#"python3 -c "import sys; sys.exit(1)""#,
        )
        .await;

        let plan = crate::app_core::selfmod_inventory::get_plan_from_config(&cfg, &plan_id)
            .await
            .unwrap()
            .unwrap();
        let changes: Vec<ChangeRecord> = serde_json::from_str(&plan.changes_json).unwrap();
        let err = apply_via_git_worktree_at(
            &repo_dir,
            &plan,
            &changes,
            &[],
            &[r#"python3 -c "import sys; sys.exit(1)""#.to_string()],
            "full_only",
            false,
            &sec,
            &cfg,
        )
        .await
        .unwrap_err()
        .to_string();

        assert!(err.contains("Worktree kept at"));
        let content_after = std::fs::read_to_string(&file_path).unwrap();
        assert_eq!(content_after, old_content);

        let expected_wt = repo_dir
            .join(".omen")
            .join("selfmod-worktrees")
            .join(&plan_id);
        assert!(expected_wt.exists());
    }

    #[tokio::test]
    async fn selfmod_apply_rolls_back_on_failed_validation() {
        let tmp_db = std::env::temp_dir().join(format!("omen_selfmod_{}.db", uuid::Uuid::new_v4()));
        let cfg = tmp_sqlite_config(&tmp_db);
        let sec = permissive_security();
        let dir = std::env::temp_dir().join(format!("omen_selfmod_dir_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let file_path = dir.join("a.txt");
        let file_path_str = file_path.to_string_lossy().to_string();

        let old_content = "old\n";
        std::fs::write(&file_path, old_content).unwrap();
        let new_content = "new\n";
        let plan_id = uuid::Uuid::new_v4().to_string();

        insert_plan(
            &cfg,
            &plan_id,
            &file_path_str,
            old_content,
            new_content,
            r#"python3 -c "import sys; sys.exit(1)""#,
        )
        .await;

        let tool = SelfModApplyTool;
        let err = tool
            .execute(
                serde_json::json!({ "plan_id": plan_id, "strategy": "inplace", "validation_mode": "full_only" }),
                &sec,
                &cfg,
            )
            .await
            .unwrap_err()
            .to_string();
        assert!(err.contains("rolled back"));

        let content_after = std::fs::read_to_string(&file_path).unwrap();
        assert_eq!(content_after, old_content);

        let plan = crate::app_core::selfmod_inventory::get_plan_from_config(&cfg, &plan_id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(plan.status, "rolled_back");
    }

    #[tokio::test]
    async fn selfmod_apply_marks_applied_on_success() {
        let tmp_db = std::env::temp_dir().join(format!("omen_selfmod_{}.db", uuid::Uuid::new_v4()));
        let cfg = tmp_sqlite_config(&tmp_db);
        let sec = permissive_security();
        let dir = std::env::temp_dir().join(format!("omen_selfmod_dir_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let file_path = dir.join("a.txt");
        let file_path_str = file_path.to_string_lossy().to_string();

        let old_content = "old\n";
        std::fs::write(&file_path, old_content).unwrap();
        let new_content = "new\n";
        let plan_id = uuid::Uuid::new_v4().to_string();

        insert_plan(
            &cfg,
            &plan_id,
            &file_path_str,
            old_content,
            new_content,
            r#"python3 -c "print('ok')""#,
        )
        .await;

        let tool = SelfModApplyTool;
        let out = tool
            .execute(
                serde_json::json!({ "plan_id": plan_id, "strategy": "inplace", "validation_mode": "full_only" }),
                &sec,
                &cfg,
            )
            .await
            .unwrap();
        assert!(out.contains("applied successfully"));

        let content_after = std::fs::read_to_string(&file_path).unwrap();
        assert_eq!(content_after, new_content);

        let plan = crate::app_core::selfmod_inventory::get_plan_from_config(&cfg, &plan_id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(plan.status, "applied");
    }

    #[tokio::test]
    async fn selfmod_apply_refuses_when_stale() {
        let tmp_db = std::env::temp_dir().join(format!("omen_selfmod_{}.db", uuid::Uuid::new_v4()));
        let cfg = tmp_sqlite_config(&tmp_db);
        let sec = permissive_security();
        let dir = std::env::temp_dir().join(format!("omen_selfmod_dir_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let file_path = dir.join("a.txt");
        let file_path_str = file_path.to_string_lossy().to_string();

        let old_content = "old\n";
        std::fs::write(&file_path, old_content).unwrap();
        let new_content = "new\n";
        let plan_id = uuid::Uuid::new_v4().to_string();

        insert_plan(
            &cfg,
            &plan_id,
            &file_path_str,
            old_content,
            new_content,
            r#"python3 -c "print('ok')""#,
        )
        .await;

        // Modify file after planning (stale).
        std::fs::write(&file_path, "different\n").unwrap();

        let tool = SelfModApplyTool;
        let err = tool
            .execute(
                serde_json::json!({ "plan_id": plan_id, "strategy": "inplace", "validation_mode": "full_only" }),
                &sec,
                &cfg,
            )
            .await
            .unwrap_err()
            .to_string();
        assert!(err.to_ascii_lowercase().contains("stale plan"));

        // Ensure it didn't overwrite the file.
        let content_after = std::fs::read_to_string(&file_path).unwrap();
        assert_eq!(content_after, "different\n");
    }

    #[test]
    fn extract_diagnostics_surfaces_failed_cargo_tests() {
        let output = r#"
running 2 tests
test example::passes ... ok
test example::fails ... FAILED

failures:

---- example::fails stdout ----
thread 'example::fails' panicked at src/example.rs:42:9:
assertion failed: left == right

test result: FAILED. 1 passed; 1 failed; 0 ignored
error: test failed, to rerun pass `--bin omen`
"#;

        let diagnostics = extract_diagnostics(output, false);
        assert!(diagnostics.contains("test example::fails ... FAILED"));
        assert!(diagnostics.contains("thread 'example::fails' panicked"));
        assert!(diagnostics.contains("error: test failed"));
    }
}
