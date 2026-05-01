## name

**Syntax:**
```rs
fn name(&self) -> &str { "document_codebase" }
```

**Description:**
Provides the unique identifier string for this tool instance within the agent system.

**Returns:**
The constant string `"document_codebase"`.

**Example:**
```rs
let tool_name = my_tool.name();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocumentCodebaseTool](DocumentCodebaseTool.md)
- [SeeAlsoMode](SeeAlsoMode.md)
- [parse_see_also_mode](parse_see_also_mode.md)
- [DocCuration](DocCuration.md)
- [CuratedSymbol](CuratedSymbol.md)
- [CuratedRef](CuratedRef.md)
- [SymbolKey](SymbolKey.md)
- [SeeAlsoTarget](SeeAlsoTarget.md)
<!-- OMEN:SEE_ALSO:END -->
