## FileViewMode

**Syntax:**
```rs
enum FileViewMode {
    Raw,
    Map,
    Focus,
    Delta,
    Hybrid,
}
```

**Description:**
Defines various operational modes for viewing file content within an agent tool, determining how changes or data should be presented to the user.

**Parameters:**
(None)

**Returns:**
(N/A - Enumeration Type)

**Example:**
```rs
let current_mode = FileViewMode::Delta; // View only differences since last save
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CodeRepresentation](CodeRepresentation.md)
- [parse_representation](parse_representation.md)
- [parse_file_view_mode](parse_file_view_mode.md)
- [generate_file_map](generate_file_map.md)
- [extract_structural_symbols](extract_structural_symbols.md)
- [extract_rust_symbol](extract_rust_symbol.md)
- [extract_go_symbol](extract_go_symbol.md)
- [extract_python_symbol](extract_python_symbol.md)
<!-- OMEN:SEE_ALSO:END -->
