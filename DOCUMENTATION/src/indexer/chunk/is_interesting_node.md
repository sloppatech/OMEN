## is_interesting_node

**Syntax:**
```rs
fn is_interesting_node(node: tree_sitter::Node) -> bool;
```

**Description:**
Determines whether a given AST node represents a significant top-level declaration or item definition. It returns `true` if the node matches specific kinds such as functions, structs, enums, traits, implementations, modules, types, constants, or static items.

**Parameters:**
- `node` — The tree-sitter AST node to evaluate for significance.

**Returns:**
`true` if the node is a recognized significant item; otherwise `false`.

**Example:**
```rs
let node = /* ... */;
if is_interesting_node(node) {
    process_item(&node);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Chunk](Chunk.md)
- [chunk_document](chunk_document.md)
- [chunk_rust](chunk_rust.md)
- [collect_chunks](collect_chunks.md)
- [extract_symbol_name](extract_symbol_name.md)
- [collapse_body](collapse_body.md)
- [basic_chunk](basic_chunk.md)
<!-- OMEN:SEE_ALSO:END -->
