## apply_via_git_worktree_at

**Syntax:**
```rs
async fn apply_via_git_worktree_at(
    repo_root: &std::path::Path,
    plan: &crate::app_core::selfmod_inventory::SelfModPlan,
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
Applies a self-modification plan safely by isolating changes in a detached Git worktree before committing them to the main repository. It validates file modifications and executes test commands within this isolated environment to prevent unintended side effects on the working tree.

**Parameters:**
- `repo_root` — The root directory path of the target Git repository.
- `plan` — The modification plan containing metadata, intent, and impact details.
- `changes` — A slice of `ChangeRecord` items defining file content modifications to apply.
- `targeted` — Specific validation commands prioritized for execution if provided.
- `fallback` — Fallback validation commands executed if targeted fails or is empty.
- `validation_mode` — String determining the execution strategy (e.g., "full_only").
- `include_warnings` — Boolean flag enabling warning details in diagnostic output.
- `security` — Configuration object enforcing security constraints on paths and commands.
- `config` — Application configuration state used for status updates and inventory management.

**Returns:**
A result containing a success message string describing the plan ID and elapsed time, or an error detailing validation failures and worktree diagnostics if the operation fails.

**Example:**
```rs
// Internal call within the selfmod executor loop; requires full system context:
let status = apply_via_git_worktree_at(
    &repo_path,
    &plan,
    &changes,
    &targeted_cmds,
    &fallback_cmds,
    "default",
    true,
    &security_cfg,
    &app_config
).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [run_git](run_git.md)
- [validation_diagnostics_from_commands](validation_diagnostics_from_commands.md)
- [worktree_target_path](worktree_target_path.md)
- [apply_via_git_worktree](apply_via_git_worktree.md)
- [lexical_resolve_under](lexical_resolve_under.md)
<!-- OMEN:SEE_ALSO:END -->
