## name

**Syntax:**
```rs
fn name(&self) -> &str
```

**Description:**
Returns the constant identifier string used to register and recognize this self-modification cleanup utility.

**Returns:**
A reference to the literal "selfmod_cleanup".

**Example:**
```rs
// Retrieve the tool's identity
let tool_name = cleanup_tool.name();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SelfModCleanupTool](SelfModCleanupTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [git_worktrees_under_selfmod](git_worktrees_under_selfmod.md)
- [permissive_security](permissive_security.md)
- [git_init_repo](git_init_repo.md)
- [selfmod_cleanup_removes_selfmod_worktree](selfmod_cleanup_removes_selfmod_worktree.md)
<!-- OMEN:SEE_ALSO:END -->
