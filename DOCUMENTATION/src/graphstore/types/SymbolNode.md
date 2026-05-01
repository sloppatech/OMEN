## SymbolNode

**Syntax:**
```rs
pub struct SymbolNode {
    pub file_path: String,
    pub name: String,
    pub kind: String,
    pub line: i64,
    pub end_line: i64,
    pub signature: Option<String>,
}
```

**Description:**
Represents a node in the graph store containing metadata for code symbols, including location and declaration details.

**Example:**
```rs
let symbol = SymbolNode {
    file_path: "src/main.rs".to_string(),
    name: "init".to_string(),
    kind: "function".to_string(),
    line: 10,
    end_line: 15,
    signature: Some("fn init()"),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [NodeRef](NodeRef.md)
- [EdgeKind](EdgeKind.md)
- [as_str](as_str.md)
- [from_str](from_str.md)
- [FileNode](FileNode.md)
- [Edge](Edge.md)
- [ImpactNode](ImpactNode.md)
<!-- OMEN:SEE_ALSO:END -->
