## description

**Syntax:**
```rs
fn description(&self) -> &str;
```

**Description:**
Returns a concise, token-efficient map of the entire repository. This method extracts key symbols and uses PageRank to rank files by importance, providing a structured overview of the codebase architecture.

**Example:**
```rs
let doc = tool.description();
println!("Tool purpose: {}", doc);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [RepoMapTool](RepoMapTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
