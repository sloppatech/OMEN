## description

**Syntax:**
```rs
fn description(&self) -> &str
```

**Description:**
Returns a human-readable summary explaining the tool's purpose and available options.

**Returns:**
A string describing how to use the git diff tool, including support for staged changes and file filtering.

**Example:**
```rs
let help_text = git_diff_tool.description();
println!("{}", help_text);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [GitDiffTool](GitDiffTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
