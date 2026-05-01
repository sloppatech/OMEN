## render_artifact_content

**Syntax:**
```rs
fn render_artifact_content(artifact: &ContextArtifact) -> String
```

**Description:**
Formats the raw content of a given `ContextArtifact` based on its specific kind, applying necessary prefixes or wrapping it in context tags for consistent output representation.

**Parameters:**
- `artifact`: A reference to the `ContextArtifact` whose content needs to be rendered and formatted.

**Returns:**
A `String` containing the fully processed and formatted version of the artifact's content.

**Example:**
```rs
// Render a file context artifact, automatically adding source and mode metadata.
let file_artifact = ContextArtifact { 
    kind: ArtifactKind::FileFocus, 
    source: "path/to/file", 
    compression_mode: "text", 
    content: "File content here".to_string() 
};

render_artifact_content(&file_artifact) 
// Returns: "[FILE_CONTEXT] source: path/to/file\nmode: text\n\nFile content here"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ensure_prefixed](ensure_prefixed.md)
- [AssemblyArtifactSnapshot](AssemblyArtifactSnapshot.md)
- [DroppedAssemblyArtifactSnapshot](DroppedAssemblyArtifactSnapshot.md)
- [AssemblyPlanSnapshot](AssemblyPlanSnapshot.md)
- [SeenFileBasis](SeenFileBasis.md)
- [PromptAssemblySessionState](PromptAssemblySessionState.md)
- [is_managed_system_message](is_managed_system_message.md)
- [is_managed_system_content](is_managed_system_content.md)
<!-- OMEN:SEE_ALSO:END -->
