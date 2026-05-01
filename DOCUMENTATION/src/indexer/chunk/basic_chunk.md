## basic_chunk

**Syntax:**
```rs
fn basic_chunk(content: &str) -> Vec<Chunk>
```

**Description:**
Splits source code content into line-based chunks for indexing, each containing up to 40 lines with metadata about their positions.

**Parameters:**
- `content` — The input string to be split into chunks.

**Returns:**
A vector of Chunk objects representing non-overlapping segments of the original content.

**Example:**
```rs
let chunks = basic_chunk(code_content); // Returns Vec<Chunk> with line ranges
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Chunk](Chunk.md)
- [chunk_document](chunk_document.md)
- [chunk_rust](chunk_rust.md)
- [collect_chunks](collect_chunks.md)
- [is_interesting_node](is_interesting_node.md)
- [extract_symbol_name](extract_symbol_name.md)
- [collapse_body](collapse_body.md)
<!-- OMEN:SEE_ALSO:END -->
