## description

**Syntax:**
```rs
fn description(&self) -> &str;
```

**Description:**
Returns a string describing the purpose of the cleanup operation, which involves removing stale selfmod git worktrees and pruning them. This method is intended for use following failed `selfmod_apply` operations that utilized the `git_worktree` strategy.

**Parameters:**
None

**Example:**
```rs
let tool = MyTool::new();
println!("{}", tool.description());
// Output: "Clean up kept selfmod git worktrees under `.omen/selfmod-worktrees/*` and run `git worktree prune`. Use this after failed `selfmod_apply` with strategy=git_worktree."
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SelfModCleanupTool](SelfModCleanupTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
- [git_worktrees_under_selfmod](git_worktrees_under_selfmod.md)
- [permissive_security](permissive_security.md)
- [git_init_repo](git_init_repo.md)
- [selfmod_cleanup_removes_selfmod_worktree](selfmod_cleanup_removes_selfmod_worktree.md)
<!-- OMEN:SEE_ALSO:END -->
