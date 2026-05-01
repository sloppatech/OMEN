## parse_file_view_mode

**Syntax:**
```rs
fn parse_file_view_mode(args: &serde_json::Value) -> FileViewMode
```

**Description:**
Parses a JSON argument map to determine the desired file view mode, returning `FileViewMode::Raw` if no valid "view" key is provided.

**Parameters:**
- `args` — A reference to a parsed `serde_json::Value` containing potential configuration arguments.

**Returns:**
The corresponding `FileViewMode` enum value based on the content of the JSON arguments.

**Example:**
```rs
// Given an argument map {"view": "map"}
let args = serde_json::json!({"view": "map"});
let mode = parse_file_view_mode(&args); // mode will be FileViewMode::Map
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [FileViewMode](FileViewMode.md)
- [CodeRepresentation](CodeRepresentation.md)
- [parse_representation](parse_representation.md)
- [generate_file_map](generate_file_map.md)
- [extract_structural_symbols](extract_structural_symbols.md)
- [extract_rust_symbol](extract_rust_symbol.md)
- [extract_go_symbol](extract_go_symbol.md)
- [extract_python_symbol](extract_python_symbol.md)
<!-- OMEN:SEE_ALSO:END -->
