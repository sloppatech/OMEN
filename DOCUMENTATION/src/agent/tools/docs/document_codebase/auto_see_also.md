## auto_see_also

**Syntax:**
```rs
fn auto_see_also(
    current: &SymbolKey,
    file_tags: &[crate::indexer::Tag],
    doc_root: &std::path::Path,
    root: &std::path::Path,
    file_path: &std::path::Path,
    snippet: &str,
    max: usize,
) -> Vec<SeeAlsoTarget>
```

**Description:**
Analyzes a source file to generate a list of related symbols for the "See Also" documentation section. It identifies candidate functions, structs, enums, or traits mentioned in the code snippet and sorts them by relevance (referenced symbols first, then by line number).

**Parameters:**
- `current` — The symbol currently being documented; used to exclude itself from the results.
- `file_tags` — A slice of indexed tags (`Tag`) representing all symbols found in the file.
- `doc_root` — The root directory for generated documentation files.
- `root` — The project root path, used to resolve relative paths for symbol lookup.
- `file_path` — The path to the source file currently being processed.
- `snippet` — The raw source code text of the current function, used to extract identifiers and detect references.
- `max` — The maximum number of related symbols to include in the returned list.

**Returns:**
A vector of `SeeAlsoTarget` objects, sorted by relevance (referenced items first) and limited by the `max` parameter. Each target contains a symbol key and the calculated path to its documentation file.

**Example:**
```rs
// Simulating a call where 'my_util' is referenced in the snippet
let related = auto_see_also(
    &current_symbol, 
    &file_tags, 
    &doc_root, 
    &project_root, 
    "src/lib.rs",
    "pub fn main() { my_util(); }",
    5
);
// Returns a Vec<SeeAlsoTarget> containing 'my_util' at the top of the list.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SymbolKey](SymbolKey.md)
- [SeeAlsoTarget](SeeAlsoTarget.md)
- [rust_identifiers_in_snippet](rust_identifiers_in_snippet.md)
- [name](name.md)
<!-- OMEN:SEE_ALSO:END -->
