## Tag

**Syntax:**
```rs
pub struct Tag {
    pub name: String,
    pub kind: String,
    pub line: usize,
    pub end_line: usize,
    pub signature: Option<String>,
}
```

**Description:**
Represents a symbol discovered by the indexer, storing its identifier, classification type, and precise source code location range.

**Example:**
```rs
// Creating a tag for an indexed function definition
let func_tag = Tag {
    name: "process_data".to_string(),
    kind: "function".to_string(),
    line: 42,
    end_line: 50,
    signature: Some("fn process_data() -> Result<()>"),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [extract_tags](extract_tags.md)
- [rust_tag_query_sha256](rust_tag_query_sha256.md)
- [extract_rust_tags](extract_rust_tags.md)
- [rust_item_signature](rust_item_signature.md)
- [normalize_sig](normalize_sig.md)
- [extract_go_tags](extract_go_tags.md)
- [extract_c_tags](extract_c_tags.md)
<!-- OMEN:SEE_ALSO:END -->
