## description

**Syntax:**
```rs
fn description(&self) -> &str;
```

**Description:**
Returns a concise summary of the tool's function, which involves ingesting rustdoc JSON files into global or project databases and optionally embedding them into Qdrant for hybrid retrieval.

**Parameters:**
None (instance method).

**Example:**
```rs
// Usage within an agent tool configuration
let desc = my_tool.description();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocsIngestRustdocJsonTool](DocsIngestRustdocJsonTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
