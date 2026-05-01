## CuratedRef

**Syntax:**
```rs
pub struct CuratedRef {
    pub file: String,
    pub name: String,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub line: Option<usize>,
}
```

**Description:**
Represents a reference to a specific code element within a documentated codebase. It captures the source file and symbol name along with optional metadata regarding the element's type and location.

**Parameters:**
- `file` — The path or name of the source file containing the referenced item.
- `name` — The identifier name of the specific code element (e.g., function, struct).
- `kind` — Optional string describing the type or category of the element (defaults to `None`).
- `line` — Optional integer indicating the starting line number in the source file (defaults to `0` if not provided).

**Returns:**
N/A (This is a data structure, not a function).

**Example:**
```rs
let ref = CuratedRef {
    file: "src/agent/tools.rs".to_string(),
    name: "document_codebase".to_string(),
    kind: Some("function".to_string()),
    line: Some(49),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [DocumentCodebaseTool](DocumentCodebaseTool.md)
- [SeeAlsoMode](SeeAlsoMode.md)
- [parse_see_also_mode](parse_see_also_mode.md)
- [DocCuration](DocCuration.md)
- [CuratedSymbol](CuratedSymbol.md)
- [SymbolKey](SymbolKey.md)
- [SeeAlsoTarget](SeeAlsoTarget.md)
<!-- OMEN:SEE_ALSO:END -->
