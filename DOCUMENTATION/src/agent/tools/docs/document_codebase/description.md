## description

**Syntax:**
```rs
fn description(&self) -> &str
```

**Description:**
Returns a textual explanation of the tool's purpose: to traverse a directory deterministically and generate Delphi 5-style Markdown documentation for code symbols using an LLM. It highlights features like per-symbol file generation, progress state tracking for resumability, and real-time reporting.

**Parameters:**
None.

**Example:**
```rs
let doc = tool.description();
// doc: "Walk a directory deterministically..."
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
