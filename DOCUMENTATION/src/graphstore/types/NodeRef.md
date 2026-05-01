## NodeRef

**Syntax:**
```rs
pub enum NodeRef {
    File { path: String },
    Symbol {
        file: String,
        name: String,
        line: i64,
        kind: String,
    },
}
```

**Description:**
Represents a reference to either a physical source file or a specific symbol within a file. It distinguishes between direct file paths and symbolic locations containing metadata like line number and type.

**Parameters:**
N/A (This is an enumeration type).

**Example:**
```rs
// Example: Creating a NodeRef for a file path
let node = NodeRef::File {
    path: "/src/main.rs".to_string(),
};

// Example: Creating a NodeRef for a symbol
let symbol_node = NodeRef::Symbol {
    file: "types.rs".to_string(),
    name: "NodeRef".to_string(),
    line: 4,
    kind: "enum".to_string(),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EdgeKind](EdgeKind.md)
- [as_str](as_str.md)
- [from_str](from_str.md)
- [FileNode](FileNode.md)
- [SymbolNode](SymbolNode.md)
- [Edge](Edge.md)
- [ImpactNode](ImpactNode.md)
<!-- OMEN:SEE_ALSO:END -->
