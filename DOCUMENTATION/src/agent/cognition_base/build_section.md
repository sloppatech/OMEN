## build_section

**Syntax:**
```rs
fn build_section(tools: &ToolRegistry) -> String
```

**Description:**
Constructs a formatted documentation string combining the current ADR index and registered tool signatures. It wraps the generated content in a header containing a computed hash for version tracking.

**Parameters:**
- `tools` — A reference to the `ToolRegistry` used to retrieve available tool schemas.

**Returns:**
A single `String` containing the formatted documentation block, starting with `[COGNITION_BASE hash=...]` followed by the scope notes and lists of ADRs and tools.

**Example:**
```rs
let registry = ToolRegistry::new();
// ... register tools ...
let doc = build_section(&registry);
println!("{}", doc);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [short_hash](short_hash.md)
- [summarize_adrs](summarize_adrs.md)
- [tool_signatures](tool_signatures.md)
- [inject_if_missing](inject_if_missing.md)
<!-- OMEN:SEE_ALSO:END -->
