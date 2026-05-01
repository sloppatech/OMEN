## fmt

**Syntax:**
```rs
fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
```

**Description:**
Writes a human-readable string representation of the enum variant to the provided format buffer.

**Parameters:**
- `self` — A reference to the enum instance whose name is to be formatted.
- `f` — The mutable formatter object used to write the resulting string.

**Returns:**
A `std::fmt::Result` indicating success or failure during the writing process.

**Example:**
```rs
// Assuming 'context' is an instance of this enum
let s = format!("{}", context); // Prints "tool_router", "scp", etc., depending on variant
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [fmt](fmt_2.md)
- [ArtifactKind](ArtifactKind.md)
- [CompressionMode](CompressionMode.md)
- [ArtifactPriority](ArtifactPriority.md)
- [ContextArtifact](ContextArtifact.md)
- [new](new.md)
- [with_basis](with_basis.md)
- [with_delta_from](with_delta_from.md)
<!-- OMEN:SEE_ALSO:END -->
