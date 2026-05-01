## rust_item_signature

**Syntax:**
```rs
fn rust_item_signature(node: &tree_sitter::Node, content: &str) -> Option<String>
```

**Description:**
Extracts and normalizes the signature header for a Rust item node by slicing out the body block if present, or falling back to text before the first brace or semicolon. It returns `None` only if the resulting head is empty after trimming.

**Parameters:**
- `node` — The tree-sitter AST node representing the Rust item (e.g., function, struct).
- `content` — The original source code string used to slice and normalize the text.

**Returns:**
An optional normalized signature string if a valid header was found; otherwise `None`.

**Example:**
```rs
// Input: "fn foo() { println!(); }"
// Output: Some("fn foo()")
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [normalize_sig](normalize_sig.md)
- [Tag](Tag.md)
- [extract_tags](extract_tags.md)
- [rust_tag_query_sha256](rust_tag_query_sha256.md)
- [extract_rust_tags](extract_rust_tags.md)
- [extract_go_tags](extract_go_tags.md)
- [extract_c_tags](extract_c_tags.md)
<!-- OMEN:SEE_ALSO:END -->
