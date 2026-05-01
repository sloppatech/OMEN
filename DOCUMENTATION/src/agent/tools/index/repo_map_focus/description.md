## description

**Syntax:**
```rs
fn description(&self) -> &str;
```

**Description:**
Returns a descriptive string explaining that this tool generates a detailed repository map for specific files, including all symbols and their direct dependencies. It indicates the tool is intended for scenarios requiring deep inspection of a particular codebase section.

**Example:**
```rs
let desc = repo_tool.description();
// desc: "Generate a detailed repo map for a specific set of files..."
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [RepoMapFocusTool](RepoMapFocusTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
