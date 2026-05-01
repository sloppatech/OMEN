## description

**Syntax:**
```rs
fn description(&self) -> &str
```

**Description:**
Returns a string describing the self-modification plan application process, which includes test-gated validation and automatic rollback on failure. For `git_worktree` strategies, it specifies that a clean repository is required and worktrees are retained under `.omen/selfmod-worktrees/<plan_id>` upon validation failure.

**Parameters:**
None (Method of `self`).

**Returns:**
A reference to the documentation string describing the plan's behavior and constraints.

**Example:**
```rs
let doc = plan.description();
println!("Plan: {}", doc);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ChangeRecord](ChangeRecord.md)
- [SelfModApplyTool](SelfModApplyTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
- [extract_diagnostics](extract_diagnostics.md)
- [ensure_command_allowed](ensure_command_allowed.md)
- [atomic_write](atomic_write.md)
<!-- OMEN:SEE_ALSO:END -->
