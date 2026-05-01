## DocCuration

**Syntax:**
```rs
struct DocCuration {
    #[serde(default)]
    symbols: Vec<CuratedSymbol>,
}
```

**Description:**
Represents a container for curated symbols used by the codebase documentation agent. The `symbols` field holds the list of documented elements, defaulting to an empty vector if deserialized without data.

**Example:**
```rs
let curation = DocCuration { symbols: vec![] };
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CuratedSymbol](CuratedSymbol.md)
- [DocumentCodebaseTool](DocumentCodebaseTool.md)
- [SeeAlsoMode](SeeAlsoMode.md)
- [parse_see_also_mode](parse_see_also_mode.md)
- [CuratedRef](CuratedRef.md)
- [SymbolKey](SymbolKey.md)
- [SeeAlsoTarget](SeeAlsoTarget.md)
<!-- OMEN:SEE_ALSO:END -->
