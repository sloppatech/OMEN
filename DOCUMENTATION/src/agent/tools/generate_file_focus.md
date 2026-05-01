## generate_file_focus

**Syntax:**
```rs
fn generate_file_focus(path_str: &str, content: &str, query: &str, radius: usize) -> String
```

**Description:**
Processes file content to generate a structured report that highlights all occurrences of a given search query, including specified surrounding context lines.

**Parameters:**
- `path_str` — The filesystem path where the analyzed content was found.
- `content` — The full text content (lines) of the file being searched.
- `query` — The string pattern that must be matched within the file content.
- `radius` — The number of lines before and after a match that should be included in the context display.

**Returns:**
A formatted `String` containing the focus report, listing matches, surrounding context, and indicating no results if necessary.

**Example:**
```rs
// Assuming file content is "Line 1\nLine 2\nMatch Line"
let path = "/src/file.rs";
let content = "Line 1\nLine 2\nMatch Line";
let query = "line";
let radius = 0;

generate_file_focus(path, content, query, radius)
// Output structure (simplified):
// File focus: /src/file.rs — query "line" (3 match(es))
//     1 | Line 1
//     2 | Line 2
//  >>> 3 | Match Line
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CodeRepresentation](CodeRepresentation.md)
- [parse_representation](parse_representation.md)
- [FileViewMode](FileViewMode.md)
- [parse_file_view_mode](parse_file_view_mode.md)
- [generate_file_map](generate_file_map.md)
- [extract_structural_symbols](extract_structural_symbols.md)
- [extract_rust_symbol](extract_rust_symbol.md)
- [extract_go_symbol](extract_go_symbol.md)
<!-- OMEN:SEE_ALSO:END -->
