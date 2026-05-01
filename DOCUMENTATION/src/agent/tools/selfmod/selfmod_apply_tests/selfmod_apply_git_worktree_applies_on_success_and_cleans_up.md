## selfmod_apply_git_worktree_applies_on_success_and_cleans_up

**Syntax:**
```rs
async fn selfmod_apply_git_worktree_applies_on_success_and_cleans_up()
```

**Description:**
Unit test verifying that applying changes via a git worktree succeeds and cleans up temporary worktree directories upon completion.

**Example:**
```rs
// Run within the test suite to verify apply_via_git_worktree_at behavior
selfmod_apply_git_worktree_applies_on_success_and_cleans_up().await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [permissive_security](permissive_security.md)
- [tmp_sqlite_config](tmp_sqlite_config.md)
- [git_init_repo](git_init_repo.md)
- [insert_plan](insert_plan.md)
- [hash](hash.md)
- [selfmod_apply_git_worktree_keeps_worktree_on_failure_and_does_not_modify_main_repo](selfmod_apply_git_worktree_keeps_worktree_on_failure_and_does_not_modify_main_repo.md)
- [selfmod_apply_rolls_back_on_failed_validation](selfmod_apply_rolls_back_on_failed_validation.md)
- [selfmod_apply_marks_applied_on_success](selfmod_apply_marks_applied_on_success.md)
<!-- OMEN:SEE_ALSO:END -->
