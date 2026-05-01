## as_str

**Syntax:**
```rs
pub fn as_str(&self) -> &'static str
```

**Description:**
Converts the current `EdgeKind` instance into its corresponding string representation. This method is used to obtain a static label for the edge type at runtime.

**Returns:**
A `'static str` representing one of "contains", "ref", "call", or "mod" depending on the variant of `EdgeKind`.

**Example:**
```rs
let kind = EdgeKind::Call;
println!("{}", kind.as_str()); // Outputs: call
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EdgeKind](EdgeKind.md)
- [NodeRef](NodeRef.md)
- [from_str](from_str.md)
- [FileNode](FileNode.md)
- [SymbolNode](SymbolNode.md)
- [Edge](Edge.md)
- [ImpactNode](ImpactNode.md)
<!-- OMEN:SEE_ALSO:END -->
