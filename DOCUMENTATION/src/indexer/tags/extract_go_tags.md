## extract_go_tags

**Syntax:**
```rs
fn extract_go_tags(content: &str) -> Result<Vec<Tag>>
```

**Description:**
Parses Go source content to identify and extract definitions for functions, types, structs, and interfaces. It returns a vector of `Tag` objects containing the name, kind, and line number for each discovered symbol.

**Parameters:**
- `content` — The Go source code string to be analyzed for symbol extraction.

**Returns:**
A `Result` containing a vector of `Tag` structs if parsing succeeds, or an error if regex compilation or processing fails.

**Example:**
```rs
// Given content:
/* func Foo() {} 
   type Bar struct{} */

let tags = extract_go_tags(content).unwrap();
// Result: [Tag { name: "Foo", kind: "fn", line: 0 }, Tag { name: "Bar", kind: "struct", line: 1 }]
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Tag](Tag.md)
- [extract_tags](extract_tags.md)
- [rust_tag_query_sha256](rust_tag_query_sha256.md)
- [extract_rust_tags](extract_rust_tags.md)
- [rust_item_signature](rust_item_signature.md)
- [normalize_sig](normalize_sig.md)
- [extract_c_tags](extract_c_tags.md)
<!-- OMEN:SEE_ALSO:END -->
