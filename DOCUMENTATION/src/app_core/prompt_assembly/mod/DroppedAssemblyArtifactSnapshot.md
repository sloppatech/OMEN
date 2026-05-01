## DroppedAssemblyArtifactSnapshot

**Syntax:**
```rs
pub struct DroppedAssemblyArtifactSnapshot {
    pub artifact: AssemblyArtifactSnapshot,
    pub reason: String,
}
```

**Description:**
Represents a snapshot of an assembly artifact that was dropped or failed to process. This structure captures the resulting state and the specific reason for the drop.

**Parameters:**
- `artifact` — The snapshot data of the artifact that was dropped.
- `reason` — A detailed string explaining why the artifact could not be processed or was intentionally dropped.

**Example:**
```rs
// Creating a snapshot when an assembly fails validation
let failed_snapshot = DroppedAssemblyArtifactSnapshot {
    artifact: AssemblyArtifactSnapshot::from_bytes(data),
    reason: "Validation failed due to missing dependencies.".to_string(),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AssemblyArtifactSnapshot](AssemblyArtifactSnapshot.md)
- [AssemblyPlanSnapshot](AssemblyPlanSnapshot.md)
- [SeenFileBasis](SeenFileBasis.md)
- [PromptAssemblySessionState](PromptAssemblySessionState.md)
- [is_managed_system_message](is_managed_system_message.md)
- [is_managed_system_content](is_managed_system_content.md)
- [render_artifact_message](render_artifact_message.md)
- [snapshot_from_plan](snapshot_from_plan.md)
<!-- OMEN:SEE_ALSO:END -->
