## ContextArtifact

**Syntax:**
```rs
pub struct ContextArtifact {
    kind: ArtifactKind,
    source: String,
    content: String,
    content_hash: String,
    basis_hash: Option<String>,
    delta_from: Option<String>,
    token_estimate: usize,
    compression_mode: CompressionMode,
    priority: ArtifactPriority,
    provenance: String,
}
```

**Description:**
Represents a structured piece of data or context generated during processing. It tracks the content's source, identity (hashes), and metadata necessary for versioning and caching decisions.

**Fields:**
- `kind`: The specific type or category of the artifact.
- `source`: A stable identifier indicating where the artifact originated (e.g., file path).
- `content`: The raw string content of the artifact.
- `content_hash`: The SHA-256 hash of the content, used for deduplication and tracking changes.
- `basis_hash`: An optional hash identifying the version against which this artifact was diffed (if using delta compression).
- `delta_from`: An optional human-readable label indicating the basis for a delta calculation.
- `token_estimate`: An estimate of the token size required to represent this artifact.
- `compression_mode`: The method used for compressing or storing the artifact data.
- `priority`: Defines the importance or processing priority level of the artifact.
- `provenance`: A free-form string providing audit trail information about how and when the artifact was created.

**Example:**
```rs
let my_artifact = ContextArtifact {
    kind: ArtifactKind::File,
    source: "/path/to/file".into(),
    content: "Hello World".into(),
    content_hash: "a1b2c3d4...".into(),
    basis_hash: None,
    delta_from: None,
    token_estimate: 50,
    compression_mode: CompressionMode::None,
    priority: ArtifactPriority::High,
    provenance: "manual upload v1".into(),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ArtifactKind](ArtifactKind.md)
- [CompressionMode](CompressionMode.md)
- [ArtifactPriority](ArtifactPriority.md)
- [fmt](fmt.md)
- [fmt](fmt_2.md)
- [new](new.md)
- [with_basis](with_basis.md)
- [with_delta_from](with_delta_from.md)
<!-- OMEN:SEE_ALSO:END -->
