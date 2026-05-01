## FileNode

**Syntax:**
```rs
pub struct FileNode {
    pub path: String,
    pub lang: String,
    pub cache_key: String,
    pub modified_ms: i64,
}
```

**Description:**
Represents a file node in the graph store, encapsulating metadata required for tracking and caching analysis results.

**Parameters:**
- `path` — The absolute or relative path to the source file.
- `lang` — The programming language identifier associated with the file content.
- `cache_key` — A unique string used to identify this node within the caching system.
- `modified_ms` — The last modification timestamp of the file in milliseconds since epoch.

**Returns:**
N/A (This is a struct definition, not a function).

**Example:**
```rs
let node = FileNode {
    path: String::from("src/main.rs"),
    lang: String::from("rust"),
    cache_key: String::from("abc123xyz"),
    modified_ms: 1709856420000,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [NodeRef](NodeRef.md)
- [EdgeKind](EdgeKind.md)
- [as_str](as_str.md)
- [from_str](from_str.md)
- [SymbolNode](SymbolNode.md)
- [Edge](Edge.md)
- [ImpactNode](ImpactNode.md)
<!-- OMEN:SEE_ALSO:END -->
