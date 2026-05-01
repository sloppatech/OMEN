## UIState

**Syntax:**
```rs
pub struct UIState {
    pub connected: bool,
    pub model_name: String,
    pub loaded_model_id: Option<String>,
    pub model_loaded: bool,
    pub session_id: String,
    pub chat_history: Vec<Message>,
    pub session_name: String,
    pub generating: bool,
    pub loading: bool,
    pub input_buffer: String,
    pub focus: String,
    // ... (omitted for brevity in signature display)
    pub unsafe_selfmod_enabled: bool,
}
```

**Description:**
`UIState` encapsulates the complete runtime state of the user interface, including connection status, model configuration, session management, and various view toggles. It tracks real-time data such as generation progress, tool execution logs, context token usage, and detailed health or security audit information for the entire application lifecycle.

**Parameters:**
- *None (Struct Definition)*

**Returns:**
- *N/A*

**Example:**
```rs
// Check if a model is currently loaded before attempting to use it
if ui_state.model_loaded && !ui_state.generating {
    // Proceed with inference or state update
}

// Access the latest error message if one exists
if let Some(err) = &ui_state.error_message {
    log_error(err);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [UIMcpServer](UIMcpServer.md)
- [UIToolCallEntry](UIToolCallEntry.md)
- [UIToolCall](UIToolCall.md)
- [new](new.md)
- [sync_from_archon](sync_from_archon.md)
<!-- OMEN:SEE_ALSO:END -->
