## session_state

**Syntax:**
```rs
fn session_state() -> &'static Mutex<HashMap<String, PromptAssemblySessionState>>
```

**Description:**
Retrieves a static reference to the mutable map holding all current prompt assembly sessions. If no such state exists, it initializes and returns a new protected map.

**Parameters:**
None

**Returns:**
A static reference to a `Mutex` containing a `HashMap` mapping session IDs (Strings) to their respective session states.

**Example:**
```rs
let state_mutex = session_state();
// Acquire the lock before accessing or modifying the map
let mut state = state_mutex.lock().unwrap(); 
// Access/modify state here...
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PromptAssemblySessionState](PromptAssemblySessionState.md)
- [AssemblyArtifactSnapshot](AssemblyArtifactSnapshot.md)
- [DroppedAssemblyArtifactSnapshot](DroppedAssemblyArtifactSnapshot.md)
- [AssemblyPlanSnapshot](AssemblyPlanSnapshot.md)
- [SeenFileBasis](SeenFileBasis.md)
- [is_managed_system_message](is_managed_system_message.md)
- [is_managed_system_content](is_managed_system_content.md)
- [render_artifact_message](render_artifact_message.md)
<!-- OMEN:SEE_ALSO:END -->
