## chunk_rust

**Syntax:**
```rust
fn chunk_rust(content: &str) -> Vec<Chunk>
```

**Description:**
Parses Rust source code using `tree-sitter` to extract logical code chunks. If parsing fails or yields no results, it falls back to a basic splitting strategy via `basic_chunk`.

**Parameters:**
- `content` — The Rust source code string to be processed and chunked.

**Returns:**
A vector of `Chunk` objects representing the parsed segments of the input code.

**Example:**
```rust
let chunks = chunk_rust("fn main() { println!(\"Hello\"); }");
// Returns a Vec<Chunk> containing the function body or basic split result
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Chunk](Chunk.md)
- [collect_chunks](collect_chunks.md)
- [basic_chunk](basic_chunk.md)
- [chunk_document](chunk_document.md)
- [is_interesting_node](is_interesting_node.md)
- [extract_symbol_name](extract_symbol_name.md)
- [collapse_body](collapse_body.md)
<!-- OMEN:SEE_ALSO:END -->
