## name

**Syntax:**
```rs
fn name(&self) -> &str { "docs_ingest_directory" }
```

**Description:**
Returns the unique identifier string for this tool instance.

**Returns:**
A static reference to the literal string `"docs_ingest_directory"`.

**Example:**
```rs
let id = my_tool.name(); // Result: "docs_ingest_directory"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocsIngestDirectoryTool](DocsIngestDirectoryTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
