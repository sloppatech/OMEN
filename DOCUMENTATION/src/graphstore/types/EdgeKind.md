## EdgeKind

**Syntax:**
```rs
pub enum EdgeKind {
    Contains,
    Ref,
    Call,
    Mod,
}
```

**Description:**
Represents the different types of relationships or edges within a graph store. Each variant defines a specific semantic connection between nodes.

**Parameters:**
None (Enumeration type)

**Returns:**
N/A

**Example:**
```rs
let edge_type: EdgeKind = EdgeKind::Call;
match edge_type {
    EdgeKind::Contains => println!("Containment relationship"),
    EdgeKind::Ref => println!("Reference relationship"),
    EdgeKind::Call => println!("Function call relationship"),
    EdgeKind::Mod => println!("Modification relationship"),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [NodeRef](NodeRef.md)
- [as_str](as_str.md)
- [from_str](from_str.md)
- [FileNode](FileNode.md)
- [SymbolNode](SymbolNode.md)
- [Edge](Edge.md)
- [ImpactNode](ImpactNode.md)
<!-- OMEN:SEE_ALSO:END -->
