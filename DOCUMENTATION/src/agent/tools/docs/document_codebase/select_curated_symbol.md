## select_curated_symbol

**Syntax:**
```rs
fn select_curated_symbol<'a>(cur: &'a DocCuration, current: &SymbolKey) -> Option<&'a CuratedSymbol>
```

**Description:**
Selects the most specific `CuratedSymbol` from a `DocCuration` by matching file, name, line number, and kind in decreasing order of specificity. Returns the best match found or `None` if no suitable symbol exists.

**Parameters:**
- `cur` — The document curation containing the collection of symbols to search.
- `current` — The `SymbolKey` containing the file, name, line number, and kind used for filtering matches.

**Returns:**
An optional reference to a `CuratedSymbol` if a unique match is found through the hierarchy of filters; otherwise returns `None`.

**Example:**
```rs
// Attempting to find a specific function symbol in the curation
let result = select_curated_symbol(&doc_curation, &target_key);
if let Some(symbol) = result {
    println!("Found: {}", symbol.name);
} else {
    println!("Symbol not found or ambiguous.");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocCuration](DocCuration.md)
- [CuratedSymbol](CuratedSymbol.md)
- [SymbolKey](SymbolKey.md)
- [name](name.md)
- [DocumentCodebaseTool](DocumentCodebaseTool.md)
- [SeeAlsoMode](SeeAlsoMode.md)
- [parse_see_also_mode](parse_see_also_mode.md)
- [CuratedRef](CuratedRef.md)
<!-- OMEN:SEE_ALSO:END -->
