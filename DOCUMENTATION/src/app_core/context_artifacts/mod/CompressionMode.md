## CompressionMode

**Syntax:**
```rs
enum CompressionMode { Raw, Map, Focus, Delta, Hybrid }
```

**Description:**
Defines various modes used to compress or summarize artifact data based on context and required fidelity.

**Example:**
```rs
let mode = CompressionMode::Focus; // Use focused summary for network transfer
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ArtifactKind](ArtifactKind.md)
- [fmt](fmt.md)
- [fmt](fmt_2.md)
- [ArtifactPriority](ArtifactPriority.md)
- [ContextArtifact](ContextArtifact.md)
- [new](new.md)
- [with_basis](with_basis.md)
- [with_delta_from](with_delta_from.md)
<!-- OMEN:SEE_ALSO:END -->
