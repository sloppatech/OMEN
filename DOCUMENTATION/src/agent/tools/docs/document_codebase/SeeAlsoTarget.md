## SeeAlsoTarget

**Syntax:**
```rs
struct SeeAlsoTarget {
    key: SymbolKey,
    doc_path: std::path::PathBuf, // absolute path
}
```

**Description:**
Represents a target location for "See Also" documentation links in the codebase. Contains the symbol identifier and its associated documentation file path.

**Fields:**
- `key` — The SymbolKey identifying which symbol this target relates to
- `doc_path` — Absolute filesystem path to the documentation file

**Example:**
```rs
let target = SeeAlsoTarget {
    key: SymbolKey::new("MyClass"),
    doc_path: PathBuf::from("/docs/class_myclass.md")
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SymbolKey](SymbolKey.md)
- [DocumentCodebaseTool](DocumentCodebaseTool.md)
- [SeeAlsoMode](SeeAlsoMode.md)
- [parse_see_also_mode](parse_see_also_mode.md)
- [DocCuration](DocCuration.md)
- [CuratedSymbol](CuratedSymbol.md)
- [CuratedRef](CuratedRef.md)
<!-- OMEN:SEE_ALSO:END -->
