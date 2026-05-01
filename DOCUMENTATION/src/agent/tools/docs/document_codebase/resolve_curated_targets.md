## resolve_curated_targets

**Syntax:**
```rs
fn resolve_curated_targets(
    curated: &CuratedSymbol,
    symbol_index: &std::collections::BTreeMap<(String, String, usize), SeeAlsoTarget>,
) -> Result<Vec<SeeAlsoTarget>>
```

**Description:**  
Resolves `see_also` references from a curated symbol by matching them against entries in the provided symbol index. It handles both specific line-numbered targets and ambiguous name-based lookups that are filtered by kind if specified.

**Parameters:**
- `curated` — A reference to the `CuratedSymbol` containing the list of `see_also` references to resolve.
- `symbol_index` — A BTreeMap mapping file, symbol name, and line number tuples to their corresponding `SeeAlsoTarget` entries for lookup.

**Returns:**  
A vector of resolved `SeeAlsoTarget` objects if all references are successfully matched; otherwise, an error describing why a target was not found or was ambiguous.

**Example:**
```rs
// Assuming 'curated' contains a reference to "module::function" at line 10
let targets = resolve_curated_targets(&my_curated, &index_map)?;
// 'targets' now holds the resolved SeeAlsoTarget for that specific function definition
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CuratedSymbol](CuratedSymbol.md)
- [SeeAlsoTarget](SeeAlsoTarget.md)
- [name](name.md)
- [DocumentCodebaseTool](DocumentCodebaseTool.md)
- [SeeAlsoMode](SeeAlsoMode.md)
- [parse_see_also_mode](parse_see_also_mode.md)
- [DocCuration](DocCuration.md)
- [CuratedRef](CuratedRef.md)
<!-- OMEN:SEE_ALSO:END -->
