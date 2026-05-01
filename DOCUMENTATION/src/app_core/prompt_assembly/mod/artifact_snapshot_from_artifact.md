## artifact_snapshot_from_artifact

**Syntax:**
```rs
fn artifact_snapshot_from_artifact(artifact: &ContextArtifact) -> AssemblyArtifactSnapshot
```

**Description:**
Creates an `AssemblyArtifactSnapshot` by copying essential metadata fields from a provided reference to a `ContextArtifact`.

**Parameters:**
- `artifact` — A reference to the source `ContextArtifact` containing the snapshot data.

**Returns:**
An initialized `AssemblyArtifactSnapshot` structure populated with values from the input artifact.

**Example:**
```rs
let context_art = // ... obtain ContextArtifact instance;
let snapshot = artifact_snapshot_from_artifact(&context_art);
// Use 'snapshot' for assembly process steps
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AssemblyArtifactSnapshot](AssemblyArtifactSnapshot.md)
- [DroppedAssemblyArtifactSnapshot](DroppedAssemblyArtifactSnapshot.md)
- [AssemblyPlanSnapshot](AssemblyPlanSnapshot.md)
- [SeenFileBasis](SeenFileBasis.md)
- [PromptAssemblySessionState](PromptAssemblySessionState.md)
- [is_managed_system_message](is_managed_system_message.md)
- [is_managed_system_content](is_managed_system_content.md)
- [render_artifact_message](render_artifact_message.md)
<!-- OMEN:SEE_ALSO:END -->
