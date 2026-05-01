## description

**Syntax:**
```rs
fn description(&self) -> &str;
```

**Description:**
Returns a textual summary of the codebase indexing process, including semantic search support and symbol extraction capabilities. This method describes how the tool walks project directories, parses files with tree-sitter, creates chunks, and manages incremental updates in the database.

**Example:**
```rs
let index = CodebaseIndex::new();
println!("Task: {}", index.description());
// Output: Index the codebase for semantic search...
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CodebaseIndexTool](CodebaseIndexTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
