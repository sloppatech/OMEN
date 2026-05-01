## name

**Syntax:**
```rs
fn name(&self) -> &str
```

**Description:**
Returns the unique identifier string for this tool instance within the agent system.

**Returns:**
The constant string literal `"docs_ingest_rustdoc_json"`.

**Example:**
```rs
let tool_id = my_tool.name();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocsIngestRustdocJsonTool](DocsIngestRustdocJsonTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
