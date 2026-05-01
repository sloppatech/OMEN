## with_delta_from

**Syntax:**
```rs
fn with_delta_from(mut self, delta_from: impl Into<String>) -> Self
```

**Description:**
Sets the `delta_from` field of the context artifact using a provided string value.

**Parameters:**
- `delta_from`: The source version or identifier from which the change delta originates.

**Returns:**
A new instance of the context artifact with the updated `delta_from` value.

**Example:**
```rs
ContextArtifact::with_delta_from(source_context, "v1.0").expect("Failed to set delta");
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
