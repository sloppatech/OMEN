## SeeAlsoMode

**Syntax:**
```rust
pub enum SeeAlsoMode {
    None,
    Auto,
    Curated,
    Both,
}
```

**Description:**
Defines the strategy for generating "See Also" documentation links within a codebase. It controls whether no links are generated, if they should be inferred automatically, limited to a curated set, or a combination of both methods.

**Parameters:**
- `None` — Disables generation of "See Also" links entirely.
- `Auto` — Automatically infers related documentation topics based on code analysis heuristics.
- `Curated` — Generates links only from a manually defined or pre-approved list of references.
- `Both` — Combines automatically inferred links with the curated set to maximize coverage.

**Returns:**
N/A (Enumeration type).

**Example:**
```rust
// Usage example in Rust context
let mode = SeeAlsoMode::Auto;
match mode {
    SeeAlsoMode::None => log!("No 'See Also' links generated."),
    SeeAlsoMode::Auto => generate_auto_links(),
    SeeAlsoMode::Curated => apply_curated_list(),
    SeeAlsoMode::Both => combine_both_sources(),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocumentCodebaseTool](DocumentCodebaseTool.md)
- [parse_see_also_mode](parse_see_also_mode.md)
- [DocCuration](DocCuration.md)
- [CuratedSymbol](CuratedSymbol.md)
- [CuratedRef](CuratedRef.md)
- [SymbolKey](SymbolKey.md)
- [SeeAlsoTarget](SeeAlsoTarget.md)
<!-- OMEN:SEE_ALSO:END -->
