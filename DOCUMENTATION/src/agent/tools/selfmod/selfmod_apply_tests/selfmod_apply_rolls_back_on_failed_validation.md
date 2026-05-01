## selfmod_apply_rolls_back_on_failed_validation

**Syntax:**
```rs
fn selfmod_apply_rolls_back_on_failed_validation() -> impl Future<Output = ()>
```

**Description:**
This test verifies that when a `selfmod` apply operation fails validation, the tool rolls back all file changes to their original state. It confirms that the plan status is updated to "rolled_back" upon such a failure.

**Parameters:**
None (this is a unit test function).

**Returns:**
None (returns a future resolving to `()`).

**Example:**
```rs
// Minimal usage context within a test suite:
selfmod_apply_rolls_back_on_failed_validation().await;
// The file content remains "old\n" and plan status becomes "rolled_back" after the failure.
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
- [selfmod_apply_marks_applied_on_success](selfmod_apply_marks_applied_on_success.md)
<!-- OMEN:SEE_ALSO:END -->
