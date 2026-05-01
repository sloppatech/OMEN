## sync_from_archon

**Syntax:**
```rs
pub fn sync_from_archon(&mut self, archon_state: &ArchonState)
```

**Description:**
Synchronizes the current UI state fields with the values provided in an `ArchonState` instance. It updates connection status, model information, generation flags, error messages, session details, tool call logs, and structured context data.

**Parameters:**
- `archon_state` — A reference to the source `ArchonState` containing the latest system data to be mirrored in the UI state.

**Example:**
```rs
// minimal usage example
ui_state.sync_from_archon(&current_archon_state);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [UIToolCallEntry](UIToolCallEntry.md)
- [UIState](UIState.md)
- [UIMcpServer](UIMcpServer.md)
- [UIToolCall](UIToolCall.md)
- [new](new.md)
<!-- OMEN:SEE_ALSO:END -->
