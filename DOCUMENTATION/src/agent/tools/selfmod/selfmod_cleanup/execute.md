## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, _config: &Config) -> Result<String>
```

**Description:**
Performs a cleanup of `git` worktrees managed by the selfmod system. It identifies orphaned or target-specific worktrees and removes them from the repository while cleaning up associated filesystem directories.

**Parameters:**
- `args` — A JSON value containing optional parameters:
  - `dry_run` (bool): If true, returns a report of actions without executing them (default: true).
  - `plan_id` (str): Filters operations to a specific plan ID; if omitted, all managed worktrees are considered.
  - `path` (str): The root directory to scan for worktrees (default: current directory).
- `security` — Configuration used to validate the provided path against security constraints.
- `_config` — General configuration object (unused in this function).

**Returns:**
A formatted string summarizing the cleanup results, including counts of removed worktrees and directories, or a dry-run report listing items that would be removed.

**Example:**
```rs
// Dry run to list targets for plan "alpha"
let result = execute(&self, 
    json!({ "dry_run": true, "plan_id": "alpha", "path": "/project/root" }), 
    &security_config, 
    &config
).await?;
println!("{}", result);

// Force cleanup of all orphaned worktrees
let result = execute(&self, 
    json!({ "dry_run": false, "path": "." }), 
    &security_config, 
    &config
).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [git_worktrees_under_selfmod](git_worktrees_under_selfmod.md)
- [SelfModCleanupTool](SelfModCleanupTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [permissive_security](permissive_security.md)
- [git_init_repo](git_init_repo.md)
- [selfmod_cleanup_removes_selfmod_worktree](selfmod_cleanup_removes_selfmod_worktree.md)
<!-- OMEN:SEE_ALSO:END -->
