## docs_search

**Syntax:**
```rs
pub fn name(&self) -> &str;
```

**Description:**
Returns the identifier string for this tool, uniquely identifying it as `docs_search`. This method allows the agent to reference or verify the specific documentation search capability.

**Parameters:**
- *None* (Instance method on a tool struct).

**Returns:**
`&str` — The static string literal `"docs_search"`.

**Example:**
```rs
let tool = DocsSearchTool::new();
if tool.name() == "docs_search" {
    println!("Using documentation search engine.");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocsSearchTool](DocsSearchTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
