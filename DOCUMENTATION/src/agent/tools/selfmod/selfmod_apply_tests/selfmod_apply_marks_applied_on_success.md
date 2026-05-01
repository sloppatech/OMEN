## selfmod_apply_marks_applied_on_success

**Syntax:**
```rs
async fn selfmod_apply_marks_applied_on_success()
```

**Description:**
This test verifies that the `SelfModApplyTool` correctly applies an edit plan and marks its status as "applied" upon successful execution in full validation mode. It ensures file content is updated to the target state and the database record reflects the applied outcome.

**Parameters:**
None (unit test function).

**Returns:**
N/A (test assertion routine, panics on failure).

**Example:**
```rs
// Minimal usage within a test suite:
async fn run_selfmod_apply_marks_applied_on_success() {
    let tmp_db = std::env::temp_dir().join(format!("omen_selfmod_{}.db", uuid::Uuid::new_v4()));
    let cfg = tmp_sqlite_config(&tmp_db);
    let sec = permissive_security();
    
    // Setup plan and execute tool as shown in original source...
    // ... (setup code omitted for brevity)
    
    let out = SelfModApplyTool
        .execute(serde_json::json!({ "plan_id": id, "strategy": "inplace", "validation_mode": "full_only" }), &sec, &cfg)
        .await.unwrap();

    assert!(out.contains("applied successfully"));
    // Cleanup and assertions follow...
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [permissive_security](permissive_security.md)
- [tmp_sqlite_config](tmp_sqlite_config.md)
- [insert_plan](insert_plan.md)
- [hash](hash.md)
- [git_init_repo](git_init_repo.md)
- [selfmod_apply_git_worktree_applies_on_success_and_cleans_up](selfmod_apply_git_worktree_applies_on_success_and_cleans_up.md)
- [selfmod_apply_git_worktree_keeps_worktree_on_failure_and_does_not_modify_main_repo](selfmod_apply_git_worktree_keeps_worktree_on_failure_and_does_not_modify_main_repo.md)
- [selfmod_apply_rolls_back_on_failed_validation](selfmod_apply_rolls_back_on_failed_validation.md)
<!-- OMEN:SEE_ALSO:END -->
