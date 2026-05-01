## selfmod_apply_git_worktree_keeps_worktree_on_failure_and_does_not_modify_main_repo

**Syntax:**
```rs
async fn selfmod_apply_git_worktree_keeps_worktree_on_failure_and_does_not_modify_main_repo()
```

**Description:**
Test verifying that `apply_via_git_worktree_at` preserves the worktree directory on failure and leaves the main repository unchanged. Ensures error recovery state is maintained for debugging.

**Parameters:**
None (test function)

**Returns:**
None (test function, uses assertions)

**Example:**
```rs
// Test demonstrates expected behavior when apply_via_git_worktree_at fails:
// 1. Worktree directory preserved at .omen/selfmod-worktrees/<plan_id>
// 2. Original file content unchanged after failure
// 3. Error message contains "Worktree kept at" for troubleshooting
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [permissive_security](permissive_security.md)
- [tmp_sqlite_config](tmp_sqlite_config.md)
- [git_init_repo](git_init_repo.md)
- [insert_plan](insert_plan.md)
- [hash](hash.md)
- [selfmod_apply_git_worktree_applies_on_success_and_cleans_up](selfmod_apply_git_worktree_applies_on_success_and_cleans_up.md)
- [selfmod_apply_rolls_back_on_failed_validation](selfmod_apply_rolls_back_on_failed_validation.md)
- [selfmod_apply_marks_applied_on_success](selfmod_apply_marks_applied_on_success.md)
<!-- OMEN:SEE_ALSO:END -->
