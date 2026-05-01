## extract_structural_symbols

**Syntax:**
```rs
fn extract_structural_symbols(lines: &[&str], ext: &str) -> String
```

**Description:**
Analyzes an array of source code lines, detecting and formatting key structural symbols (e.g., functions, classes, structs) based on the provided language extension.

**Parameters:**
- `lines` — A slice of string references containing the source code, analyzed line by line.
- `ext` — The file extension (e.g., "rs", "go", "py") used to determine which symbol extraction logic to apply.

**Returns:**
A formatted `String` listing all detected structural symbols, prefixed with their respective line numbers and the language header. Returns a specific message if no symbols are found.

**Example:**
```rs
// Assuming lines contain code and ext is "rs"
let source_lines = &["fn calculate() {}", "struct MyData {}"];
let result = extract_structural_symbols(source_lines, "rs");
/*
result will contain:
Symbols:
  L    1  fn calculate() {}
  L    2  struct MyData {}
*/
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [extract_rust_symbol](extract_rust_symbol.md)
- [extract_go_symbol](extract_go_symbol.md)
- [extract_python_symbol](extract_python_symbol.md)
- [extract_generic_symbol](extract_generic_symbol.md)
- [new](new.md)
- [CodeRepresentation](CodeRepresentation.md)
- [parse_representation](parse_representation.md)
- [FileViewMode](FileViewMode.md)
<!-- OMEN:SEE_ALSO:END -->
