## description

**Syntax:**
```rs
pub fn description(&self) -> &str;
```

**Description:**
Returns a string literal describing the purpose of the search tool. The message indicates that it searches Rust documentation stored in OMEN databases, covering both global libraries (std/ratatui) and per-project sources.

**Parameters:**
- None

**Example:**
```rs
let doc_tool = DocsSearchTool::new();
println!("{}", doc_tool.description());
// Output: Search Rust documentation stored in OMEN docs databases (global std/ratatui + per-project).
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocsSearchTool](DocsSearchTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
