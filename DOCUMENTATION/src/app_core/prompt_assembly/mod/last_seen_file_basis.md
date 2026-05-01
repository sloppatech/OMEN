## last_seen_file_basis

**Syntax:**
```rs
fn last_seen_file_basis(session_id: &str, path: &str) -> Option<SeenFileBasis>
```

**Description:**
Retrieves the recorded metadata (basis) for a specific file within a given user session. Returns `None` if the session or file was not found.

**Parameters:**
- `session_id` — The unique identifier of the user session to check.
- `path` — The file system path of the file whose basis is being requested.

**Returns:**
An `Option<SeenFileBasis>` containing the last recorded details of the file, or `None`.

**Example:**
```rs
let id = "user_abc";
let file_path = "/home/project/main.rs";

if let Some(basis) = last_seen_file_basis(id, file_path) {
    println!("File was last seen: {:?}", basis);
} else {
    // File has never been recorded for this session
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SeenFileBasis](SeenFileBasis.md)
- [session_state](session_state.md)
- [AssemblyArtifactSnapshot](AssemblyArtifactSnapshot.md)
- [DroppedAssemblyArtifactSnapshot](DroppedAssemblyArtifactSnapshot.md)
- [AssemblyPlanSnapshot](AssemblyPlanSnapshot.md)
- [PromptAssemblySessionState](PromptAssemblySessionState.md)
- [is_managed_system_message](is_managed_system_message.md)
- [is_managed_system_content](is_managed_system_content.md)
<!-- OMEN:SEE_ALSO:END -->
