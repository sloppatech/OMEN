## git_worktrees_under_selfmod

**Syntax:**
```rs
fn git_worktrees_under_selfmod(repo_root: &std::path::Path) -> anyhow::Result<Vec<std::path::PathBuf>>
```

**Description:**
Executes `git worktree list` to enumerate all active worktrees within the specified repository root. It filters this list to return only those paths located under a specific `.omen/selfmod-worktrees` subdirectory, resolving them to their canonical absolute paths.

**Parameters:**
- `repo_root` — The path to the root of the Git repository to query for worktrees.

**Returns:**
A vector containing the canonicalized absolute paths of valid self-modification worktrees found within the designated prefix directory. Returns an error if the git command fails or cannot be executed.

**Example:**
```rs
let root = std::path::Path::new("/home/user/project");
match git_worktrees_under_selfmod(root) {
    Ok(worktrees) => println!("Found {} self-mod worktrees", worktrees.len()),
    Err(e) => eprintln!("Failed to list worktrees: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SelfModCleanupTool](SelfModCleanupTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [permissive_security](permissive_security.md)
- [git_init_repo](git_init_repo.md)
- [selfmod_cleanup_removes_selfmod_worktree](selfmod_cleanup_removes_selfmod_worktree.md)
<!-- OMEN:SEE_ALSO:END -->
