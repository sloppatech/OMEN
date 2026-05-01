## SystemEvent

**Syntax:**
```rs
pub enum SystemEvent {
    StateSynced,
    StateUpdated,
    Connected(bool),
    ModelsAvailable(Vec<String>),
    ModelInventoryUpdated(Vec<crate::app_core::interfaces::LlmModelInfo>),
    ModelLoadStarted { model_id: String },
    SessionStarted(String),
    SessionsListed(Vec<crate::app_core::state::session_list::SessionInfo>),
    ModelLoaded(String),
    ModelUnloaded(String),
    ModelLoadFailed { model_id: String, error: String },
    NoticeIssued(String),
    MessageSaved { session_id: String },
    SessionSummaryUpdated(String),
    ConfigChanged(crate::config::Config),
    IndexStarted,
    IndexProgress { files_done: usize, files_total: usize, current_file: String },
    IndexCompleted,
    IndexFailed(String),
    DocsIngestStarted { total_files: usize },
    DocsIngestProgress { files_done: usize, files_total: usize, current_file: String },
    DocsIngestCompleted { result: String },
    DocsIngestFailed { error: String },
    DocumentationStarted { total_files: usize, total_symbols: usize },
    DocumentationProgress { total_files: usize, completed_files: usize, current_file: String, current_symbol: String, total_symbols: usize, completed_symbols: usize, elapsed_ms: u64 },
    DocumentationCompleted { documented: usize, skipped: usize, errors: usize, total_ms: u64 },
    DocumentationFailed { error: String },
    McpServerConnected { name: String, server_info: String, tool_count: usize },
    McpServerDisconnected { name: String },
    McpServerConnectionFailed { name: String, error: String },
    McpToolDiscovered { server: String, tool_name: String },
    AuditTailLoaded { lines: Vec<crate::app_core::health_logs::AuditLogLine> },
    AuditTailLoadFailed { error: String },
    LlmPhaseChanged { phase: String },
    StructuredContextInjected { scp_hash: String, file_count: usize, representation: String, supplement_blocks: usize, source: String },
    ContextSummaryPersisted { session_id: String },
    ContextSummaryFailed { reason: String },
    ContextPressureAction { threshold_pct: u8, actions: Vec<String> },
    ToolRouterActivated { session_id: String, intent: String, tool_count: usize },
    ToolArgsRepaired { session_id: String, repaired_count: usize },
    UnsafeSelfModChanged { enabled: bool },
}
```

**Description:**
The `SystemEvent` enum defines the complete set of asynchronous events used for internal state synchronization and external observability within the application core. It covers model lifecycle management, indexing progress, document ingestion, MCP server interactions, audit logging, context handling, and dynamic tool routing signals.

**Parameters:**
*(Not applicable to an enum definition; parameters are specific to individual variant constructors)*

**Returns:**
*(Not applicable to an enum definition)*

**Example:**
```rs
// Emitting a model load failure event
emit_event(SystemEvent::ModelLoadFailed {
    model_id: "llama-3-8b".to_string(),
    error: "Out of memory".to_string(),
});

// Handling index progress updates
match event {
    SystemEvent::IndexProgress { files_done, files_total, current_file } => {
        println!("Indexed {} / {}: {}", files_done, files_total, current_file);
    }
    _ => {}
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DomainEvent](DomainEvent.md)
- [UIEvent](UIEvent.md)
- [AppEvent](AppEvent.md)
- [category](category.md)
- [serialize](serialize.md)
- [deserialize](deserialize.md)
<!-- OMEN:SEE_ALSO:END -->
