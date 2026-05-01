## apply_via_git_worktree

**Syntax:**
```rs
async fn apply_via_git_worktree(
    plan: &SelfModPlan,
    changes: &[ChangeRecord],
    targeted: &[String],
    fallback: &[String],
    validation_mode: &str,
    include_warnings: bool,
    security: &SecurityConfig,
    config: &Config,
) -> Result<String>
```

**Description:**
Asynchronously applies self-modification changes to the current project directory by invoking `apply_via_git_worktree_at` with the detected repository root. It serves as a convenience wrapper for initiating git worktree-based modifications in the local environment.

**Parameters:**
- `plan` — The execution plan defining the sequence and scope of self-modifications.
- `changes` — A slice of records detailing the specific changes to be applied.
- `targeted` — A list of specific paths or components explicitly targeted for modification.
- `fallback` — A list of alternative targets to use if the primary targets are unavailable.
- `validation_mode` — A string flag determining the strictness of pre-application validation checks.
- `include_warnings` — Boolean indicating whether warning messages should be included in the output.
- `security` — Configuration object defining security constraints for the operation.
- `config` — Global application configuration parameters required for execution context.

**Returns:**
A string containing the result summary or status message upon successful completion of the git worktree operation.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [apply_via_git_worktree_at](apply_via_git_worktree_at.md)
- [run_git](run_git.md)
- [validation_diagnostics_from_commands](validation_diagnostics_from_commands.md)
- [worktree_target_path](worktree_target_path.md)
- [lexical_resolve_under](lexical_resolve_under.md)
<!-- OMEN:SEE_ALSO:END -->
