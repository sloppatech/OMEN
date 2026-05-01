## validation_diagnostics_from_commands

**Syntax:**
```rs
fn validation_diagnostics_from_commands(
    commands: &[serde_json::Value],
    include_warnings: bool,
) -> String
```

**Description:**
Extracts and formats diagnostic messages from a list of failed Git worktree commands. It aggregates stderr and stdout outputs for failures, optionally including warnings based on the `include_warnings` flag.

**Parameters:**
- `commands` — A slice of JSON values where each represents a command result containing fields like `ok`, `command`, `stderr_tail`, and `stdout_tail`.
- `include_warnings` — A boolean flag indicating whether warning-level diagnostics should be included in the output.

**Returns:**
A single string containing formatted diagnostic messages for all failed commands, separated by double newlines (`\n\n`).

**Example:**
```rs
// Assuming 'failed_commands' contains JSON entries where "ok" is false:
let report = validation_diagnostics_from_commands(&failed_commands, true);
println!("{}", report);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [apply_via_git_worktree](apply_via_git_worktree.md)
- [apply_via_git_worktree_at](apply_via_git_worktree_at.md)
- [run_git](run_git.md)
- [worktree_target_path](worktree_target_path.md)
- [lexical_resolve_under](lexical_resolve_under.md)
<!-- OMEN:SEE_ALSO:END -->
