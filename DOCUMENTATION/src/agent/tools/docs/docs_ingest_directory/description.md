## description

**Syntax:**
```rs
fn description(&self) -> &str;
```

**Description:**
Returns a textual summary of the tool's functionality, which involves ingesting directory or file documentation into OMEN databases and optionally embedding them for semantic retrieval.

**Parameters:**
- None

**Example:**
```rs
let desc = tool.description();
// Returns: "Ingest a directory (or a single file) of documentation into OMEN docs DB..."
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocsIngestDirectoryTool](DocsIngestDirectoryTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
