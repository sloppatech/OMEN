## Chunk

**Syntax:**
```rs
pub struct Chunk {
    pub content: String,
    pub start_line: usize,
    pub end_line: usize,
    #[allow(dead_code)]
    pub symbol_name: Option<String>,
}
```

**Description:**
Represents a contiguous block of source code extracted during indexing. It stores the text content along with its line number range and an optional identifier for the enclosing symbol.

**Parameters:**
- `content` — The actual string content of the chunk.
- `start_line` — The zero-based or one-based index (depending on implementation) where this chunk begins in the source file.
- `end_line` — The line index where this chunk ends.
- `symbol_name` — An optional identifier for a function, struct, or method that encloses or corresponds to this content block.

**Example:**
```rs
// Creating a minimal Chunk instance for documentation purposes
let my_chunk = Chunk {
    content: String::from("fn main() {}"),
    start_line: 5,
    end_line: 5,
    symbol_name: Some(String::from("main")),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [chunk_document](chunk_document.md)
- [chunk_rust](chunk_rust.md)
- [collect_chunks](collect_chunks.md)
- [is_interesting_node](is_interesting_node.md)
- [extract_symbol_name](extract_symbol_name.md)
- [collapse_body](collapse_body.md)
- [basic_chunk](basic_chunk.md)
<!-- OMEN:SEE_ALSO:END -->
