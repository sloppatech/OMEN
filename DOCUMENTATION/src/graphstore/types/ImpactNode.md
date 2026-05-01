## ImpactNode

**Syntax:**
```rs
pub struct ImpactNode {
    pub node: NodeRef,
    pub depth: usize,
    pub reason_path: Vec<(EdgeKind, NodeRef)>, // (edge_kind, next_node) from seed
}
```

**Description:**
Represents a specific node within the graph store that is being analyzed for its impact. It encapsulates the node reference, its traversal depth relative to a source, and the path of edges taken to reach it.

**Parameters:**
- `node` — The `NodeRef` identifying the target node in the graph.
- `depth` — A `usize` indicating how many steps away this node is from the seed node.
- `reason_path` — A vector of tuples containing `(EdgeKind, NodeRef)` pairs that trace the path from the seed to this node, explaining why it was included.

**Returns:**
N/A (This is a struct definition, not a function).

**Example:**
```rs
// Constructing an ImpactNode for analysis
let impact = ImpactNode {
    node: my_node_ref,
    depth: 2,
    reason_path: vec![
        (EdgeKind::Dependency, seed_node),
        (EdgeKind::Call, intermediate_node),
    ],
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [NodeRef](NodeRef.md)
- [EdgeKind](EdgeKind.md)
- [as_str](as_str.md)
- [from_str](from_str.md)
- [FileNode](FileNode.md)
- [SymbolNode](SymbolNode.md)
- [Edge](Edge.md)
<!-- OMEN:SEE_ALSO:END -->
