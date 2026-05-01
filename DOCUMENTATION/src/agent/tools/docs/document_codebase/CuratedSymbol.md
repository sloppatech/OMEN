## CuratedSymbol

**Syntax:**
```rs
struct CuratedSymbol {
    file: String,
    name: String,
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    line: Option<usize>,
    #[serde(default)]
    mode: Option<String>, // replace|append
    #[serde(default)]
    see_also: Vec<CuratedRef>,
}
```

**Description:**
Represents a symbol extracted and curated from the codebase, defining its location, identity, and context for documentation generation. It includes optional metadata such as symbol kind, line number, and operation mode.

**Parameters:**
- `file` — The source file path where the symbol is defined.
- `name` — The name of the symbol.
- `kind` — Optional classification or type of the symbol (e.g., function, struct).
- `line` — Optional line number in the source file where the symbol starts.
- `mode` — Optional operation mode for documentation updates: "replace" or "append".
- `see_also` — A list of related symbols (`CuratedRef`) to reference in the generated documentation.

**Example:**
```rs
let sym = CuratedSymbol {
    file: String::from("src/agent/main.rs"),
    name: String::from("process_data"),
    kind: Some(String::from("function")),
    line: Some(42),
    mode: Some(String::from("append")),
    see_also: vec![CuratedRef { symbol_name: "helper_fn".to_string(), file: "src/agent/utils.rs".to_string() }],
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CuratedRef](CuratedRef.md)
- [name](name.md)
- [DocumentCodebaseTool](DocumentCodebaseTool.md)
- [SeeAlsoMode](SeeAlsoMode.md)
- [parse_see_also_mode](parse_see_also_mode.md)
- [DocCuration](DocCuration.md)
- [SymbolKey](SymbolKey.md)
- [SeeAlsoTarget](SeeAlsoTarget.md)
<!-- OMEN:SEE_ALSO:END -->
