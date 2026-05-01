## run_git

**Syntax:**
```rs
fn run_git(repo_root: &std::path::Path, args: &[&str]) -> anyhow::Result<(bool, String, String)>
```

**Description:**
Executes a specified Git command within the given repository root and captures its exit status along with standard output and error streams. It returns an error result if the process fails to start or executes unexpectedly.

**Parameters:**
- `repo_root` — The directory path where the Git repository is located; the command will be executed in this context.
- `args` — A slice of string slices representing the Git subcommand and its arguments (e.g., `["status", "--porcelain"]`).

**Returns:**
A tuple containing:
1. A `bool` indicating whether the command exited successfully (`true`) or failed (`false`).
2. The command's standard output as a `String`.
3. The command's standard error as a `String`.

**Example:**
```rs
// Check repository status and capture details
let (success, out, err) = run_git(&repo_path, &["status", "--porcelain"])?;
if !success {
    eprintln!("Git failed: {}", err);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [apply_via_git_worktree](apply_via_git_worktree.md)
- [apply_via_git_worktree_at](apply_via_git_worktree_at.md)
- [validation_diagnostics_from_commands](validation_diagnostics_from_commands.md)
- [worktree_target_path](worktree_target_path.md)
- [lexical_resolve_under](lexical_resolve_under.md)
<!-- OMEN:SEE_ALSO:END -->
