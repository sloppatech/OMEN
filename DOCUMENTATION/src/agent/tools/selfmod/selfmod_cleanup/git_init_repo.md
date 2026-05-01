## git_init_repo

**Syntax:**
```rs
fn git_init_repo(dir: &std::path::Path);
```

**Description:**
Initializes a new Git repository in the specified directory and configures default user identity settings. It sets the email to "omen@example.com" and the username to "OMEN".

**Parameters:**
- `dir` — The path to the directory where the repository should be initialized.

**Example:**
```rs
let project_path = std::path::Path::new("/tmp/my_project");
git_init_repo(project_path);
// Creates a .git folder in /tmp/my_project with configured user details.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SelfModCleanupTool](SelfModCleanupTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [git_worktrees_under_selfmod](git_worktrees_under_selfmod.md)
- [permissive_security](permissive_security.md)
- [selfmod_cleanup_removes_selfmod_worktree](selfmod_cleanup_removes_selfmod_worktree.md)
<!-- OMEN:SEE_ALSO:END -->
