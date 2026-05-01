## selfmod_apply_refuses_when_stale

**Syntax:**
```rs
async fn selfmod_apply_refuses_when_stale()
```

**Description:**
Verifies that the `SelfModApplyTool` refuses to execute a plan if the target file has been modified since the plan was created, ensuring data integrity. The tool detects this "stale" state and aborts execution without applying changes.

**Parameters:**
- This is an integration test function; it takes no external parameters but constructs internal fixtures including a temporary database (`tmp_db`), security context (`sec`), directory path, and file paths to simulate the stale condition.

**Returns:**
Not applicable (void async function).

**Example:**
```rs
// Minimal conceptual usage: The test injects a plan where the source file content changes
// between `insert_plan` and `execute`, triggering a "stale plan" error.
// assert!(err.to_ascii_lowercase().contains("stale plan"));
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
