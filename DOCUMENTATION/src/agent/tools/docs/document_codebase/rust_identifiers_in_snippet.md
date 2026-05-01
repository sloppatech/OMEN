## rust_identifiers_in_snippet

**Syntax:**
```rs
fn rust_identifiers_in_snippet(snippet: &str) -> std::collections::HashSet<String>
```

**Description:**
Parses a Rust code snippet using Tree-sitter and extracts all unique identifiers, type names, and field names found within it. Returns an empty set if the parser fails to initialize or parse the input.

**Parameters:**
- `snippet` — A string slice containing valid (or invalid) Rust source code to analyze.

**Returns:**
A `HashSet<String>` containing unique text representations of all extracted identifiers, types, and fields from the snippet.

**Example:**
```rs
let code = "let x: MyType = obj.field;";
let ids = rust_identifiers_in_snippet(code);
// ids contains {"x", "MyType", "field"}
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
