## from_str

**Syntax:**
```rs
pub fn from_str(s: &str) -> Option<EdgeKind>
```

**Description:**
Attempts to parse a string slice into an `EdgeKind` enum variant by matching it against specific known keywords. Returns the corresponding `EdgeKind` if the string matches, or `None` otherwise.

**Parameters:**
- `s` — The input string to parse (e.g., "contains", "ref", "call", "mod").

**Returns:**
An `Option<EdgeKind>` containing the parsed variant if successful, or `None` if the input does not match any valid keyword.

**Example:**
```rs
let kind = EdgeKind::from_str("contains");
// kind is Some(EdgeKind::Contains)

let invalid = EdgeKind::from_str("unknown");
// invalid is None
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EdgeKind](EdgeKind.md)
- [NodeRef](NodeRef.md)
- [as_str](as_str.md)
- [FileNode](FileNode.md)
- [SymbolNode](SymbolNode.md)
- [Edge](Edge.md)
- [ImpactNode](ImpactNode.md)
<!-- OMEN:SEE_ALSO:END -->
