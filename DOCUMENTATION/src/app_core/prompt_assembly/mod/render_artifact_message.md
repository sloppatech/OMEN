## render_artifact_message

**Syntax:**
```rs
fn render_artifact_message(artifact: &ContextArtifact) -> Message
```

**Description:**
Constructs a standardized system message representation using the provided `ContextArtifact`. This message is typically used to inject structured data or metadata into the conversation history.

**Parameters:**
- `artifact` — A reference to the `ContextArtifact` containing the necessary data to form the artifact message content.

**Returns:**
A `Message` struct initialized with the role set to "system" and the content derived from the input artifact.

**Example:**
```rs
// Assuming 'my_artifact' is a valid ContextArtifact instance
let system_message = render_artifact_message(&my_artifact);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [render_artifact_content](render_artifact_content.md)
- [AssemblyArtifactSnapshot](AssemblyArtifactSnapshot.md)
- [DroppedAssemblyArtifactSnapshot](DroppedAssemblyArtifactSnapshot.md)
- [AssemblyPlanSnapshot](AssemblyPlanSnapshot.md)
- [SeenFileBasis](SeenFileBasis.md)
- [PromptAssemblySessionState](PromptAssemblySessionState.md)
- [is_managed_system_message](is_managed_system_message.md)
- [is_managed_system_content](is_managed_system_content.md)
<!-- OMEN:SEE_ALSO:END -->
