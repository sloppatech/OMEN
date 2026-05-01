## snapshot_from_plan

**Syntax:**
```rs
fn snapshot_from_plan(profile: impl Into<String>, plan: &PromptAssemblyPlan) -> AssemblyPlanSnapshot
```

**Description:**
Creates a comprehensive, immutable snapshot of the prompt assembly process using the provided profile and plan. This function encapsulates all necessary metrics and artifact states for review or further processing.

**Parameters:**
- `profile` — The unique identifier or context string used for this specific assembly run.
- `plan` — A reference to the detailed `PromptAssemblyPlan` containing the results of the assembly process.

**Returns:**
An `AssemblyPlanSnapshot` structure containing the finalized state, including included artifacts and records of dropped items.

**Example:**
```rs
// Assume 'current_profile' is a String and 'assembly_plan' is a PromptAssemblyPlan instance.
let snapshot = snapshot_from_plan(current_profile, assembly_plan);
println!("Snapshot created with {} included artifacts.", snapshot.included.len());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DroppedAssemblyArtifactSnapshot](DroppedAssemblyArtifactSnapshot.md)
- [AssemblyPlanSnapshot](AssemblyPlanSnapshot.md)
- [artifact_snapshot_from_artifact](artifact_snapshot_from_artifact.md)
- [AssemblyArtifactSnapshot](AssemblyArtifactSnapshot.md)
- [SeenFileBasis](SeenFileBasis.md)
- [PromptAssemblySessionState](PromptAssemblySessionState.md)
- [is_managed_system_message](is_managed_system_message.md)
- [is_managed_system_content](is_managed_system_content.md)
<!-- OMEN:SEE_ALSO:END -->
