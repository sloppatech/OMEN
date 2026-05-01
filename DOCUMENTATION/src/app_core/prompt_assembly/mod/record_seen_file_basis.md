## record_seen_file_basis

**Syntax:**
```rs
record_seen_file_basis(session_id: &str, path: &str, content: &str)
```

**Description:**
Records that a specific file has been processed within a given user session, storing the file's path, content, and hash. This ensures context awareness across multiple interactions.

**Parameters:**
- `session_id` — The unique identifier for the current user or interaction session.
- `path` — The filesystem path of the file being recorded.
- `content` — The actual text content of the file.

**Example:**
```rs
// Record a configuration file seen in the current chat session
record_seen_file_basis("user-123", "/etc/config.yaml", "key: value\n");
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
