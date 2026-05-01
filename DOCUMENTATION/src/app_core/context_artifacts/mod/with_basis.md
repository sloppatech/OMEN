## with_basis

**Syntax:**
```rs
with_basis(self, basis_hash: impl Into<String>) -> Self
```

**Description:**
Sets the internal basis hash of the context artifact for subsequent operations.

**Parameters:**
- `basis_hash` — The unique identifier (hash) representing the required basis data.

**Returns:**
A modified instance of the context artifact (`Self`).

**Example:**
```rs
let context = MyContext::with_basis("abcdef123456");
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
- [with_delta_from](with_delta_from.md)
<!-- OMEN:SEE_ALSO:END -->
