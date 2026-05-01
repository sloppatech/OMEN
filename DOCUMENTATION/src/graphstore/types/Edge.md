## Edge

**Syntax:**
```rs
pub struct Edge {
    pub src: NodeRef,
    pub kind: EdgeKind,
    pub dst: NodeRef,
}
```

**Description:**
Represents a directed connection between two nodes within the graph store. It encapsulates the source node, destination node, and the specific type of relationship connecting them.

**Parameters:**
- `src` — The reference to the source `Node` where the edge originates.
- `kind` — An `EdgeKind` enumeration defining the category or type of the connection.
- `dst` — The reference to the destination `Node` where the edge terminates.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [NodeRef](NodeRef.md)
- [EdgeKind](EdgeKind.md)
- [as_str](as_str.md)
- [from_str](from_str.md)
- [FileNode](FileNode.md)
- [SymbolNode](SymbolNode.md)
- [ImpactNode](ImpactNode.md)
<!-- OMEN:SEE_ALSO:END -->
