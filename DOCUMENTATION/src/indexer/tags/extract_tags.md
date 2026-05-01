## extract_tags

**Syntax:**
```rs
pub fn extract_tags(path: &Path, content: &str) -> Result<Vec<Tag>>
```

**Description:**
Dispatches tag extraction logic based on the file extension provided in the `path` argument, delegating to language-specific parsers for Rust, Go, and C-family sources. Returns an empty vector if the file type is unsupported or unrecognized.

**Parameters:**
- `path` — A reference to a `Path` used to determine the file's programming language via its extension.
- `content` — The raw source code string content of the file to be parsed for tags.

**Returns:**
A `Result` containing a vector of extracted `Tag` objects if parsing succeeds, or an empty vector wrapped in `Ok` for unsupported extensions.

**Example:**
```rs
// Extracts tags from a Rust source file
let path = Path::new("src/main.rs");
let content = "pub struct MyStruct { /* ... */ }";
let tags: Result<Vec<Tag>> = extract_tags(path, content);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Tag](Tag.md)
- [extract_rust_tags](extract_rust_tags.md)
- [extract_go_tags](extract_go_tags.md)
- [extract_c_tags](extract_c_tags.md)
- [rust_tag_query_sha256](rust_tag_query_sha256.md)
- [rust_item_signature](rust_item_signature.md)
- [normalize_sig](normalize_sig.md)
<!-- OMEN:SEE_ALSO:END -->
