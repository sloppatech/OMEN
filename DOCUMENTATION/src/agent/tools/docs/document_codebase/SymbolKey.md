## SymbolKey

**Syntax:**
```rs
struct SymbolKey {
    file: String, // root-relative path string
    name: String,
    line: usize,
    kind: String,
}
```

**Description:**
Represents a unique identifier for a code symbol within the document codebase. Used to track and reference specific symbols by their location and type information.

**Fields:**
- `file` — root-relative path string identifying the source file containing the symbol
- `name` — name of the symbol (e.g., function, class, variable)
- `line` — line number where the symbol is defined in the source file
- `kind` — type or category of the symbol

**Example:**
```rs
let key = SymbolKey {
    file: "src/main.rs".to_string(),
    name: "main".to_string(),
    line: 42,
    kind: "function".to_string(),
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
- [CuratedRef](CuratedRef.md)
- [SeeAlsoTarget](SeeAlsoTarget.md)
<!-- OMEN:SEE_ALSO:END -->
