## chunk_document

**Syntax:**
```rs
pub fn chunk_document(path: &Path, content: &str) -> Vec<Chunk>
```

**Description:**
Splits a document into chunks based on its file extension. If the file is Rust (`.rs`), it uses language-specific parsing; otherwise, it applies basic splitting logic.

**Parameters:**
- `path` — The path to the source file, used to determine the file type via its extension.
- `content` — The string content of the document to be chunked.

**Returns:**
A vector of `Chunk` objects containing the split segments of the document.

**Example:**
```rs
let chunks = chunk_document(&Path::new("src/main.rs"), "fn main() {}");
// Returns a Vec<Chunk> parsed by chunk_rust logic
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Chunk](Chunk.md)
- [chunk_rust](chunk_rust.md)
- [basic_chunk](basic_chunk.md)
- [collect_chunks](collect_chunks.md)
- [is_interesting_node](is_interesting_node.md)
- [extract_symbol_name](extract_symbol_name.md)
- [collapse_body](collapse_body.md)
<!-- OMEN:SEE_ALSO:END -->
