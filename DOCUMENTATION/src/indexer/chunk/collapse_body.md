## collapse_body

**Syntax:**
```rs
fn collapse_body(node: tree_sitter::Node, content: &str) -> String
```

**Description:**
Collapses the body of a code block by replacing its contents with `// ...` while preserving surrounding structure. Used to simplify code representations during indexing or parsing.

**Parameters:**
- `node` — Tree-sitter node representing the code block to collapse  
- `content` — Original source text for extraction and line processing  

**Returns:**
Modified string where inner body content between braces is replaced with a comment placeholder.

**Example:**
```rs
let collapsed = collapse_body(node, "fn foo() {\n    let x=1;\n}");
// Result: "fn foo() {    // ...\n}"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Chunk](Chunk.md)
- [chunk_document](chunk_document.md)
- [chunk_rust](chunk_rust.md)
- [collect_chunks](collect_chunks.md)
- [is_interesting_node](is_interesting_node.md)
- [extract_symbol_name](extract_symbol_name.md)
- [basic_chunk](basic_chunk.md)
<!-- OMEN:SEE_ALSO:END -->
