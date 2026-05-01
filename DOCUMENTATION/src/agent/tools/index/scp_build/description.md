## description

**Syntax:**
```rs
fn description(&self) -> &str;
```

**Description:**
Returns a string describing the tool's purpose of building and persisting a Structured Context Package (SCP), which is a deterministic, hash-addressed bundle of code context used for replayable decisions. This process supports code, `ast_nit`, or hybrid representations (with Rust file restrictions for `ast_nit`) and generates one JSON file per SCP in the output directory.

**Parameters:**
None.

**Returns:**
A string describing the functionality, including supported representations and output behavior.

**Example:**
```rs
let tool = ScpBuildTool::new();
println!("{}", tool.description());
// Output: "Build and persist a Structured Context Package (SCP):..."
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScpBuildTool](ScpBuildTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
- [estimate_tokens_heuristic](estimate_tokens_heuristic.md)
- [parse_file_ranges](parse_file_ranges.md)
- [ranges_for_file](ranges_for_file.md)
- [normalize_ranges](normalize_ranges.md)
<!-- OMEN:SEE_ALSO:END -->
