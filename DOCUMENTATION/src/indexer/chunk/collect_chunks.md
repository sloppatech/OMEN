## collect_chunks

**Syntax:**
```rs
fn collect_chunks(
    node: tree_sitter::Node,
    content: &str,
    chunks: &mut Vec<Chunk>,
    max_lines: usize,
)
```

**Description:**  
Traverses a syntax tree node to collect code segments into chunks. Small nodes are added as-is, while larger "interesting" nodes are collapsed before inclusion. Recursion avoids redundant processing of already-collected small segments.

**Parameters:**
- `node` — Tree-sitter AST node representing the current code segment  
- `content` — Original source text for extraction and symbol name resolution  
- `chunks` — Mutable vector accumulating processed Chunk objects  
- `max_lines` — Maximum line count threshold to determine chunking behavior  

**Example:**
```rs
// Collect chunks from parsed tree root with 50-line limit
let mut chunks = Vec::new();
collect_chunks(root_node, source_code, &mut chunks, 50);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Chunk](Chunk.md)
- [is_interesting_node](is_interesting_node.md)
- [extract_symbol_name](extract_symbol_name.md)
- [collapse_body](collapse_body.md)
- [chunk_document](chunk_document.md)
- [chunk_rust](chunk_rust.md)
- [basic_chunk](basic_chunk.md)
<!-- OMEN:SEE_ALSO:END -->
