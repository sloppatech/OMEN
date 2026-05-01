## selfmod_cleanup_removes_selfmod_worktree

**Syntax:**
```rs
async fn selfmod_cleanup_removes_selfmod_worktree()
```

**Description:**
This unit test verifies that the `SelfModCleanupTool` correctly identifies and removes orphaned or specified self-modification worktrees within a Git repository. It confirms that when the tool executes with a valid plan ID, it decrements the removed worktree count and deletes the corresponding directory from disk.

**Parameters:**
- None (Unit test function).

**Returns:**
None (Test function).

**Example:**
```rs
// Minimal usage concept based on the test logic:
let tool = SelfModCleanupTool;
let result = tool.execute(
    serde_json::json!({ "path": "/repo/path", "dry_run": false, "plan_id": "some-uuid" }),
    &security_context,
    &Config::default(),
).await?;

// Result contains "removed_worktrees: 1" and the worktree directory is deleted.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SelfModCleanupTool](SelfModCleanupTool.md)
- [execute](execute.md)
- [permissive_security](permissive_security.md)
- [git_init_repo](git_init_repo.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [git_worktrees_under_selfmod](git_worktrees_under_selfmod.md)
<!-- OMEN:SEE_ALSO:END -->
