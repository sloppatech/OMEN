## description

**Syntax:**
```rs
pub fn description(&self) -> &str;
```

**Description:**
Returns a text string that describes the purpose of this tool, which is to show git commit logs. The returned description includes details about the output format: commit hash, author, date, and subject for recent commits.

**Example:**
```rs
let tool = GitLog::new();
let info = tool.description();
// info == "Show git commit log. Returns commit hash, author, date, and subject for recent commits."
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [GitLogTool](GitLogTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
