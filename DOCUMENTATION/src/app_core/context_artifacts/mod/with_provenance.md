## with\_provenance

**Syntax:**
```rs
fn with_provenance(mut self, provenance: impl Into<String>) -> Self
```

**Description:**
A builder method that sets the `provenance` field of the struct instance using the provided string value.

**Parameters:**
- `provenance` — The source or context name to assign as the artifact's provenance.

**Returns:**
The modified self reference, allowing for fluent chaining with other builder methods.

**Example:**
```rs
let artifact = ContextArtifact::with_provenance("api_gateway");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ArtifactKind](ArtifactKind.md)
- [fmt](fmt.md)
- [CompressionMode](CompressionMode.md)
- [fmt](fmt_2.md)
- [ArtifactPriority](ArtifactPriority.md)
- [ContextArtifact](ContextArtifact.md)
- [new](new.md)
- [with_basis](with_basis.md)
<!-- OMEN:SEE_ALSO:END -->
