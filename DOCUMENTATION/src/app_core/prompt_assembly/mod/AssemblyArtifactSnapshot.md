## AssemblyArtifactSnapshot

**Syntax:**
```rs
pub struct AssemblyArtifactSnapshot {
    pub kind: String,
    pub source: String,
    pub compression_mode: String,
    pub token_estimate: usize,
    pub provenance: String,
    pub basis_hash: Option<String>,
    pub delta_from: Option<String>,
}
```

**Description:**
Represents a comprehensive snapshot of an assembled artifact, containing metadata such as its origin, compression method, and cryptographic identifiers. This structure facilitates tracking the full lifecycle and dependencies of generated code or assets.

**Example:**
```rs
let snapshot = AssemblyArtifactSnapshot {
    kind: "binary".to_string(),
    source: "/app/core".to_string(),
    compression_mode: "zstd".to_string(),
    token_estimate: 1024,
    provenance: "build-system".to_string(),
    basis_hash: Some("abc123xyz".to_string()),
    delta_from: None,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DroppedAssemblyArtifactSnapshot](DroppedAssemblyArtifactSnapshot.md)
- [AssemblyPlanSnapshot](AssemblyPlanSnapshot.md)
- [SeenFileBasis](SeenFileBasis.md)
- [PromptAssemblySessionState](PromptAssemblySessionState.md)
- [is_managed_system_message](is_managed_system_message.md)
- [is_managed_system_content](is_managed_system_content.md)
- [render_artifact_message](render_artifact_message.md)
- [snapshot_from_plan](snapshot_from_plan.md)
<!-- OMEN:SEE_ALSO:END -->
