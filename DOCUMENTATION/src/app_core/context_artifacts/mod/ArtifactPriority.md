## ArtifactPriority

**Syntax:**
```rs
pub enum ArtifactPriority {
    Critical = 0,
    High = 1,
    Medium = 2,
    Low = 3,
}
```

**Description:**
Defines the importance level of an artifact, which determines its likelihood of being evicted from memory based on resource budget constraints. Lower numerical values indicate higher priority and greater retention guarantee.

**Example:**
```rs
let plan_priority = ArtifactPriority::Critical;

if current_artifact.priority <= plan_priority {
    // This artifact is critical and should not be evicted.
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ArtifactKind](ArtifactKind.md)
- [fmt](fmt.md)
- [CompressionMode](CompressionMode.md)
- [fmt](fmt_2.md)
- [ContextArtifact](ContextArtifact.md)
- [new](new.md)
- [with_basis](with_basis.md)
- [with_delta_from](with_delta_from.md)
<!-- OMEN:SEE_ALSO:END -->
