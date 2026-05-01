## description

**Syntax:**
```rs
fn description(&self) -> &str;
```

**Description:**
Returns a concise explanation of the tool's purpose: generating a lightweight repository overview containing the file tree and top-level code definitions per file. This method is optimized for speed and lower cost compared to full `repo_map` operations, making it ideal for quick project orientation.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [RepoMapLiteTool](RepoMapLiteTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
