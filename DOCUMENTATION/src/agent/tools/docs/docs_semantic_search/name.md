## name

**Syntax:**
```rs
fn name(&self) -> &str;
```

**Description:**
Retrieves the identifier string associated with this semantic search tool instance. This method allows external systems to verify the specific capability or type of the agent component.

**Returns:**
A static string slice containing the literal value "docs_semantic_search".

**Example:**
```rs
let tool_name = tool.name();
println!("Using tool: {}", tool_name);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocsSemanticSearchTool](DocsSemanticSearchTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
