## ArchonState

**Syntax:**
```rs
pub struct ArchonState {
    pub active_session_id: Option<String>,
    pub model_name: String,
    pub embedding_model: String,
    pub model_loading_id: Option<String>,
    pub session_history: Vec<Message>,
    pub ui: crate::app_core::state::ui_chrome::UiChromeState,
    pub input_buffer: String,
    pub sessions: crate::app_core::state::session_list::SessionListState,
    pub pending_tool_call: Option<crate::agent::tools::ToolCall>,
    pub tool_confirm_index: usize,
    pub pending_model_change: Option<String>,
    pub model_unload_confirm_index: usize,
    pub model_declined_load: bool,
    pub menu_is_open: bool,
    pub menu_active: Option<usize>,
    pub menu_item: usize,
    pub is_loading: bool,
    pub is_generating: bool,
    pub connected: bool,
    pub available_models: Vec<String>,
    pub model_inventory: Vec<crate::app_core::interfaces::LlmModelInfo>,
    pub last_error: Option<String>,
    pub last_notice: Option<String>,
    pub tool_call_log: Vec<ToolCallEntry>,
    pub doc_progress: Option<DocProgressState>,
    pub doc_summary: Option<DocSummaryState>,
    pub mcp_servers: Vec<McpServerInfo>,
    pub health_overlay: crate::app_core::state::health_overlay::HealthOverlayState,
    pub llm_phase: Option<String>,
    pub last_structured_context: Option<StructuredContextState>,
    pub last_tool_router: Option<ToolRouterState>,
    pub unsafe_selfmod_enabled: bool,
}
```

**Description:**
Represents the complete runtime state of the Archon application core, aggregating session management, model configuration, UI chrome status, and tool execution context. It serves as the single source of truth for rendering the interface and managing agent operations within the `app_core`.

**Parameters:**
- None (Struct definition)

**Returns:**
None (Data container)

**Example:**
```rs
// Usage example to access state fields in Delphi 5 style (conceptual mapping)
let current_model = archon_state.model_name.clone();
if let Some(error_msg) = &archon_state.last_error {
    display_error(error_msg);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [StructuredContextState](StructuredContextState.md)
- [ToolRouterState](ToolRouterState.md)
- [McpServerInfo](McpServerInfo.md)
- [DocProgressState](DocProgressState.md)
- [DocSummaryState](DocSummaryState.md)
- [ToolCallEntry](ToolCallEntry.md)
- [new](new.md)
- [apply](apply.md)
<!-- OMEN:SEE_ALSO:END -->
