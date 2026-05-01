## PromptAssemblySessionState

**Syntax:**
```rs
struct PromptAssemblySessionState {
    last_assembly: Option<AssemblyPlanSnapshot>,
    seen_files: HashMap<String, SeenFileBasis>,
}
```

**Description:**
Represents the cumulative state maintained throughout a session of prompt assembly. It tracks the outcome of the last successful assembly and records which source files have already been processed to prevent redundancy.

**Example:**
```rs
// Initialize an empty session state
let initial_state = PromptAssemblySessionState {
    last_assembly: None,
    seen_files: HashMap::new(),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AssemblyPlanSnapshot](AssemblyPlanSnapshot.md)
- [SeenFileBasis](SeenFileBasis.md)
- [AssemblyArtifactSnapshot](AssemblyArtifactSnapshot.md)
- [DroppedAssemblyArtifactSnapshot](DroppedAssemblyArtifactSnapshot.md)
- [is_managed_system_message](is_managed_system_message.md)
- [is_managed_system_content](is_managed_system_content.md)
- [render_artifact_message](render_artifact_message.md)
- [snapshot_from_plan](snapshot_from_plan.md)
<!-- OMEN:SEE_ALSO:END -->
