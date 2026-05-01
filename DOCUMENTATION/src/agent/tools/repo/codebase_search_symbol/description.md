## description

**Syntax:**
```rs
fn description(&self) -> &str;
```

**Description:**
Returns a concise summary of this tool's purpose, which is to perform an exact symbol lookup by name within the codebase index. This method is optimized for finding specific symbols like functions, structs, or traits when their names are known precisely.

**Parameters:**
- None

**Example:**
```rs
// Usage within a tool definition context
let search_tool = CodebaseSearchSymbol::new();
let help_text = search_tool.description();
// "Exact symbol lookup by name in the codebase index..."
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CodebaseSearchSymbolTool](CodebaseSearchSymbolTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
