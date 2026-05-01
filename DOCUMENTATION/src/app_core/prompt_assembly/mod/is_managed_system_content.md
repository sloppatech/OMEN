## is_managed_system_content

**Syntax:**
```rs
fn is_managed_system_content(content: &str) -> bool
```

**Description:**
Checks if the provided content string begins with specific system markers such as `[ROUTER]`, `[SCP]`, or `[RETRIEVAL]`. This indicates that the content should be treated as system-generated instructions rather than user input.

**Parameters:**
- `content`: The string content to check against known system prefixes.

**Returns:**
`true` if the content starts with one of the defined managed markers; otherwise, returns `false`.

**Example:**
```rs
// Checks if a prompt chunk is a system instruction marker
let content1 = "[ROUTER]Next step...";
println!("{}", is_managed_system_content(content1)); // true

let content2 = "This is user input.";
println!("{}", is_managed_system_content(content2)); // false
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AssemblyArtifactSnapshot](AssemblyArtifactSnapshot.md)
- [DroppedAssemblyArtifactSnapshot](DroppedAssemblyArtifactSnapshot.md)
- [AssemblyPlanSnapshot](AssemblyPlanSnapshot.md)
- [SeenFileBasis](SeenFileBasis.md)
- [PromptAssemblySessionState](PromptAssemblySessionState.md)
- [is_managed_system_message](is_managed_system_message.md)
- [render_artifact_message](render_artifact_message.md)
- [snapshot_from_plan](snapshot_from_plan.md)
<!-- OMEN:SEE_ALSO:END -->
