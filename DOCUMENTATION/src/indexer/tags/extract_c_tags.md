## extract_c_tags

**Syntax:**
```rs
fn extract_c_tags(content: &str) -> Result<Vec<Tag>>
```

**Description:**
Extracts C language symbols (functions, structs, enums, and macros) from source code content using regex patterns to identify definitions and return metadata for each symbol found.

**Parameters:**
- `content` — The C source code string to parse for tags/symbols

**Returns:**
`Result<Vec<Tag>>` — On success, a vector of Tag structures containing name, kind (fn/struct/enum/macro), line number, and end_line for each extracted symbol.

**Example:**
```rs
let content = r#"
int main() { return 0; }
struct Point { int x; };
#define MAX_SIZE 100
"#;
let tags = extract_c_tags(content)?;
// Returns: [Tag { name: "main", kind: "fn" }, 
//           Tag { name: "Point", kind: "struct" }, 
//           Tag { name: "MAX_SIZE", kind: "macro" }]
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Tag](Tag.md)
- [extract_tags](extract_tags.md)
- [rust_tag_query_sha256](rust_tag_query_sha256.md)
- [extract_rust_tags](extract_rust_tags.md)
- [rust_item_signature](rust_item_signature.md)
- [normalize_sig](normalize_sig.md)
- [extract_go_tags](extract_go_tags.md)
<!-- OMEN:SEE_ALSO:END -->
