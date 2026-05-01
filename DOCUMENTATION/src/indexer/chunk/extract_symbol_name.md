## extract_symbol_name

**Syntax:**
```rs
fn extract_symbol_name(node: tree_sitter::Node, content: &str) -> Option<String>
```

**Description:**
Extracts a symbol name by traversing the children of a syntax tree node and returning the first identifier or type identifier found. If no matching child is located, it returns `None`.

**Parameters:**
- `node` — The root `tree_sitter::Node` to traverse for children.
- `content` — A string slice containing the source code used to extract text from the node's range.

**Returns:**
An `Option<String>` containing the symbol name if found, or `None`.

**Example:**
```rs
let symbol = extract_symbol_name(node, &source_code);
match symbol {
    Some(name) => println!("Found symbol: {}", name),
    None => println!("No identifier found"),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Chunk](Chunk.md)
- [chunk_document](chunk_document.md)
- [chunk_rust](chunk_rust.md)
- [collect_chunks](collect_chunks.md)
- [is_interesting_node](is_interesting_node.md)
- [collapse_body](collapse_body.md)
- [basic_chunk](basic_chunk.md)
<!-- OMEN:SEE_ALSO:END -->
