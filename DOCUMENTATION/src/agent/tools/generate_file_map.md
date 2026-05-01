## generate\_file\_map

**Syntax:**
```rs
fn generate_file_map(path_str: &str, content: &str) -> String
```

**Description:**
Creates a structured summary string for a given source file. The output varies based on the file extension, either providing structural symbols or a line preview.

**Parameters:**
- `path_str` — The full path to the file being analyzed.
- `content` — The entire content of the file as a single string.

**Returns:**
A formatted string containing a map summary (including file path, total lines, and structural symbols or line preview).

**Example:**
```rs
let map = generate_file_map("src/main.rs", "fn main() { /* content */ }");
// map will contain file metadata and structural symbols for an 'rs' file.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [extract_structural_symbols](extract_structural_symbols.md)
- [new](new.md)
- [CodeRepresentation](CodeRepresentation.md)
- [parse_representation](parse_representation.md)
- [FileViewMode](FileViewMode.md)
- [parse_file_view_mode](parse_file_view_mode.md)
- [extract_rust_symbol](extract_rust_symbol.md)
- [extract_go_symbol](extract_go_symbol.md)
<!-- OMEN:SEE_ALSO:END -->
