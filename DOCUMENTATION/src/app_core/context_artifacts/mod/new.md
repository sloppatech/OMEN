## new

**Syntax:**
```rs
fn new(kind: ArtifactKind, source: impl Into<String>, content: impl Into<String>, compression_mode: CompressionMode, priority: ArtifactPriority) -> Self
```

**Description:**
Constructs a new `Artifact` instance using the provided metadata and content details. This function calculates initial hashes and token estimates upon creation.

**Parameters:**
- `kind` — The type or category of the artifact (e.g., Image, Document).
- `source` — A string representing the source location or name of the artifact.
- `content` — The raw content data of the artifact, provided as a convertible string.
- `compression_mode` — Defines how the artifact's content is compressed or stored.
- `priority` — Determines the importance level used for processing or retrieval.

**Returns:**
A fully initialized `Artifact` structure containing all specified metadata and calculated values.

**Example:**
```rs
let artifact = Artifact::new(
    ArtifactKind::Document,
    "file:///path/to/doc.txt",
    String::from("Hello world."),
    CompressionMode::Gzip,
    ArtifactPriority::High,
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ArtifactKind](ArtifactKind.md)
- [CompressionMode](CompressionMode.md)
- [ArtifactPriority](ArtifactPriority.md)
- [hash_content](hash_content.md)
- [estimate_tokens](estimate_tokens.md)
- [fmt](fmt.md)
- [fmt](fmt_2.md)
- [ContextArtifact](ContextArtifact.md)
<!-- OMEN:SEE_ALSO:END -->
