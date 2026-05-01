## extract_rust_tags

**Syntax:**
```rs
fn extract_rust_tags(content: &str) -> Result<Vec<Tag>>
```

**Description:**
Parses Rust source code using Tree-sitter to identify and extract language constructs like functions, structs, enums, and macros. It returns a vector of `Tag` objects containing the name, kind, line numbers, and signature for each discovered item.

**Parameters:**
- `content` — The raw string content of the Rust file to be parsed.

**Returns:**
A `Result` containing a `Vec<Tag>` with extracted metadata if parsing succeeds, or an error if the source code fails to parse.

**Example:**
```rs
// Extract tags from a sample Rust module
let source = r#"
fn main() { println!("Hello"); }
struct Point { x: i32, y: i32 }
"#;

match extract_rust_tags(source) {
    Ok(tags) => {
        for tag in tags {
            println!("{} at line {}", tag.name, tag.line);
        }
    }
    Err(e) => eprintln!("Failed to extract tags: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Tag](Tag.md)
- [rust_item_signature](rust_item_signature.md)
- [extract_tags](extract_tags.md)
- [rust_tag_query_sha256](rust_tag_query_sha256.md)
- [normalize_sig](normalize_sig.md)
- [extract_go_tags](extract_go_tags.md)
- [extract_c_tags](extract_c_tags.md)
<!-- OMEN:SEE_ALSO:END -->
