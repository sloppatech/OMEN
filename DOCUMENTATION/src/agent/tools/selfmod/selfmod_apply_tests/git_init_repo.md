## git_init_repo

**Syntax:**
```rs
fn git_init_repo(dir: &std::path::Path);
```

**Description:**
Initializes a new Git repository in the specified directory and configures default user email and name for commits. This function assumes `git` is available in the system path.

**Parameters:**
- `dir` — The path to the directory where the Git repository should be initialized and configured.

**Example:**
```rs
let repo_path = std::path::Path::new("/tmp/my_project");
git_init_repo(repo_path);
// Repository at /tmp/my_project is now a git repo with user email "omen@example.com" and name "OMEN".
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [permissive_security](permissive_security.md)
- [hash](hash.md)
- [tmp_sqlite_config](tmp_sqlite_config.md)
- [insert_plan](insert_plan.md)
- [selfmod_apply_git_worktree_applies_on_success_and_cleans_up](selfmod_apply_git_worktree_applies_on_success_and_cleans_up.md)
- [selfmod_apply_git_worktree_keeps_worktree_on_failure_and_does_not_modify_main_repo](selfmod_apply_git_worktree_keeps_worktree_on_failure_and_does_not_modify_main_repo.md)
- [selfmod_apply_rolls_back_on_failed_validation](selfmod_apply_rolls_back_on_failed_validation.md)
- [selfmod_apply_marks_applied_on_success](selfmod_apply_marks_applied_on_success.md)
<!-- OMEN:SEE_ALSO:END -->
