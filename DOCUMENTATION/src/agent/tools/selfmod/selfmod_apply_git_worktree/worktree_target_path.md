## worktree_target_path

**Syntax:**
```rs
fn worktree_target_path(
    repo_root: &std::path::Path,
    worktree_root: &std::path::Path,
    change_path: &str,
) -> anyhow::Result<std::path::PathBuf>
```

**Description:**
Calculates the target path for a modification within a git worktree context by normalizing and validating the input path. It ensures absolute paths reside within the repository root before resolving them relative to the worktree directory using lexical resolution.

**Parameters:**
- `repo_root` — The root directory of the original Git repository used for validation checks.
- `worktree_root` — The target directory where the git worktree is located and the result path will be resolved under.
- `change_path` — The file or directory path to modify; if absolute, must start with `repo_root`, otherwise treated as relative.

**Returns:**
A successful `PathBuf` representing the normalized path within the worktree root, or an error if validation fails (e.g., change path located outside repo root).

**Example:**
```rs
// Calculate target for a file located in the repository root
let target = worktree_target_path(&repo_root, &worktree_root, "src/main.rs")?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [lexical_resolve_under](lexical_resolve_under.md)
- [apply_via_git_worktree](apply_via_git_worktree.md)
- [apply_via_git_worktree_at](apply_via_git_worktree_at.md)
- [run_git](run_git.md)
- [validation_diagnostics_from_commands](validation_diagnostics_from_commands.md)
<!-- OMEN:SEE_ALSO:END -->
