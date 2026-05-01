## parse_see_also_mode

**Syntax:**
```rs
fn parse_see_also_mode(args: &serde_json::Value) -> SeeAlsoMode;
```

**Description:**
Parses a configuration value from a JSON object to determine the behavior for "See Also" documentation generation. If the input key is missing or invalid, it defaults to generating both curated and auto-generated links.

**Parameters:**
- `args` — A reference to a JSON value containing the configuration arguments. It expects an optional string field named `"see_also"`.

**Returns:**
A `SeeAlsoMode` enum variant indicating the selected mode: `None`, `Auto`, `Curated`, or `Both`.

**Example:**
```rs
let config = serde_json::json!({ "see_also": "curated" });
let mode = parse_see_also_mode(&config); 
// mode is now SeeAlsoMode::Curated
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SeeAlsoMode](SeeAlsoMode.md)
- [DocumentCodebaseTool](DocumentCodebaseTool.md)
- [DocCuration](DocCuration.md)
- [CuratedSymbol](CuratedSymbol.md)
- [CuratedRef](CuratedRef.md)
- [SymbolKey](SymbolKey.md)
- [SeeAlsoTarget](SeeAlsoTarget.md)
<!-- OMEN:SEE_ALSO:END -->
