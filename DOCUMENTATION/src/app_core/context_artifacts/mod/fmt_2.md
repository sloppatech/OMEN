## fmt

**Syntax:**
```rs
fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
```

**Description:**
Implements formatted output for the enum by converting its internal variant representation into a readable string. This method is typically called when using `ToString()` or printing the value.

**Parameters:**
- `self` — The instance of the enum being formatted.
- `f` — A mutable reference to the formatter used to write the output string.

**Returns:**
A `std::fmt::Result`, indicating success or failure during the writing process.

**Example:**
```rs
let artifact = ArtifactType::Map;
// Assume 'format_output' is a function that calls fmt internally
let result = format_output(&artifact); // Writes "map" to the formatter
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [fmt](fmt.md)
- [ArtifactKind](ArtifactKind.md)
- [CompressionMode](CompressionMode.md)
- [ArtifactPriority](ArtifactPriority.md)
- [ContextArtifact](ContextArtifact.md)
- [new](new.md)
- [with_basis](with_basis.md)
- [with_delta_from](with_delta_from.md)
<!-- OMEN:SEE_ALSO:END -->
