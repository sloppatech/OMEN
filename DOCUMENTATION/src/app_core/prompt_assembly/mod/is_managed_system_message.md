## is_managed_system_message

**Syntax:**
```rs
is_managed_system_message(message: &Message) -> bool
```

**Description:**
Checks if the provided message object is classified as a system role message and contains managed content. This function is useful for differentiating core system instructions from regular user or assistant messages.

**Parameters:**
- `message` — A reference to the `Message` struct being evaluated.

**Returns:**
A boolean value (`true`) if the message has the "system" role and its content passes internal managed checks; otherwise, returns `false`.

**Example:**
```rs
let system_msg = Message { 
    role: "system".to_string(), 
    content: "Initial prompt.".into() 
};

if is_managed_system_message(&system_msg) {
    // The message is a managed system instruction.
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [is_managed_system_content](is_managed_system_content.md)
- [AssemblyArtifactSnapshot](AssemblyArtifactSnapshot.md)
- [DroppedAssemblyArtifactSnapshot](DroppedAssemblyArtifactSnapshot.md)
- [AssemblyPlanSnapshot](AssemblyPlanSnapshot.md)
- [SeenFileBasis](SeenFileBasis.md)
- [PromptAssemblySessionState](PromptAssemblySessionState.md)
- [render_artifact_message](render_artifact_message.md)
- [snapshot_from_plan](snapshot_from_plan.md)
<!-- OMEN:SEE_ALSO:END -->
