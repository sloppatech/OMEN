## AssemblyPlanSnapshot

**Syntax:**
```rs
struct AssemblyPlanSnapshot {
    profile: String,
    total_tokens: usize,
    included_count: usize,
    dropped_count: usize,
    included: Vec<AssemblyArtifactSnapshot>,
    dropped: Vec<DroppedAssemblyArtifactSnapshot>,
}
```

**Description:**
Represents a comprehensive snapshot of the assembly plan's state at a specific point in time. It tracks token usage and details which artifacts were successfully included or dropped during processing.

**Parameters:**
N/A (Struct definition)

**Returns:**
N/A (Struct definition)

**Example:**
```rs
// Creating an initial snapshot of the assembly process state
let snapshot = AssemblyPlanSnapshot {
    profile: String::from("default"),
    total_tokens: 1500,
    included_count: 3,
    dropped_count: 1,
    included: vec![],
    dropped: vec![],
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AssemblyArtifactSnapshot](AssemblyArtifactSnapshot.md)
- [DroppedAssemblyArtifactSnapshot](DroppedAssemblyArtifactSnapshot.md)
- [SeenFileBasis](SeenFileBasis.md)
- [PromptAssemblySessionState](PromptAssemblySessionState.md)
- [is_managed_system_message](is_managed_system_message.md)
- [is_managed_system_content](is_managed_system_content.md)
- [render_artifact_message](render_artifact_message.md)
- [snapshot_from_plan](snapshot_from_plan.md)
<!-- OMEN:SEE_ALSO:END -->
