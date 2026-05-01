## description

**Syntax:**
```rs
fn description(&self) -> &str;
```

**Description:**
Returns the help text associated with this tool, indicating that it shows the working tree status including staged, unstaged, and untracked files. This is functionally equivalent to running `git status --short`.

**Returns:**
A string slice containing a brief summary of the Git Status tool's purpose and behavior.

**Example:**
```rs
let help_text = git_status.description();
println!("{}", help_text);
// Output: Show the working tree status (staged, unstaged, untracked files). Equivalent to `git status --short`.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [GitStatusTool](GitStatusTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
