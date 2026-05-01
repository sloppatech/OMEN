## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value
```

**Description:**
Generates a JSON Schema object defining the configuration parameters for the `scp_build` tool, including file selection, code slicing ranges, AST representation options, and supplementary context blocks. This schema ensures inputs are validated before processing source files into SCP (Source Code Package) artifacts.

**Parameters:**
- None (this is an instance method on the builder struct).

**Returns:**
A `serde_json::Value` containing a JSON object that describes the expected input structure, including required fields like `files`, optional per-file ranges (`file_ranges`), representation modes, and various truncation or merging controls.

**Example:**
```rs
// Example usage to retrieve the schema definition
let builder = ScpBuilder::new();
let config_schema = builder.schema();
println!("{}", serde_json::to_string_pretty(&config_schema).unwrap());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScpBuildTool](ScpBuildTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
- [estimate_tokens_heuristic](estimate_tokens_heuristic.md)
- [parse_file_ranges](parse_file_ranges.md)
- [ranges_for_file](ranges_for_file.md)
- [normalize_ranges](normalize_ranges.md)
<!-- OMEN:SEE_ALSO:END -->
