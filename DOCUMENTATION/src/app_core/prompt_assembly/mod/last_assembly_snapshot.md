## last_assembly_snapshot

**Syntax:**
```rs
fn last_assembly_snapshot(session_id: &str) -> Option<AssemblyPlanSnapshot>
```

**Description:**
Retrieves the most recently saved `AssemblyPlanSnapshot` for a given session ID, if one exists in the current state. This function reads from the application's shared session state cache.

**Parameters:**
- `session_id`: The unique identifier string of the session whose snapshot is required.

**Returns:**
An `Option<AssemblyPlanSnapshot>` containing the latest plan if the session ID was found and a snapshot exists, otherwise it returns `None`.

**Example:**
```rs
let id = "user-123";
if let Some(snapshot) = last_assembly_snapshot(id) {
    println!("Found assembly plan: {:?}", snapshot);
} else {
    println!("No assembly plan found for this session.");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AssemblyPlanSnapshot](AssemblyPlanSnapshot.md)
- [session_state](session_state.md)
- [AssemblyArtifactSnapshot](AssemblyArtifactSnapshot.md)
- [DroppedAssemblyArtifactSnapshot](DroppedAssemblyArtifactSnapshot.md)
- [SeenFileBasis](SeenFileBasis.md)
- [PromptAssemblySessionState](PromptAssemblySessionState.md)
- [is_managed_system_message](is_managed_system_message.md)
- [is_managed_system_content](is_managed_system_content.md)
<!-- OMEN:SEE_ALSO:END -->
