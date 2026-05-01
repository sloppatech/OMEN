## DomainEvent

**Syntax:**
```rs
pub enum DomainEvent {
    MessageAdded(Vec<crate::llm::Message>),
    MessageChunk(String),
    MessageDone(Option<String>),
    MessageStop { content: Option<String>, reason: String },
    ToolCallStarted { name: String, args: String },
    ToolCallCompleted { name: String, args: String, result: String, elapsed_ms: u64 },
    ToolCallFailed { name: String, args: String, error: String },
    ErrorOccurred(String),
    AgentTurnComplete,
    ChatStarted,
    ChatContinued,
    ToolResumed { tool_name: String, result: String },
    ToolCallsProposed { session_id: String, calls: Vec<crate::agent::tools::ToolCall> },
    ToolPromptPresented { session_id: String, call: crate::agent::tools::ToolCall },
    ToolPromptCleared { session_id: String },
    ToolDecisionConfirmed { session_id: String, call: crate::agent::tools::ToolCall, allow_session: bool },
    ToolDecisionDenied { session_id: String, call: crate::agent::tools::ToolCall },
}
```

**Description:**
`DomainEvent` represents a comprehensive set of domain-specific facts and state changes emitted by the agent core during execution. It covers the full lifecycle of LLM messaging, tool interactions (proposals, prompts, decisions), and chat session management, serving as the primary mechanism for auditing and UI reconstruction.

**Parameters:**
- `MessageAdded(Vec<crate::llm::Message>)` — A collection of new messages added to the conversation history.
- `MessageChunk(String)` — A fragment of a message currently being streamed.
- `MessageDone(Option<String>)` — The final content string if the stream has finished, or `None` otherwise.
- `MessageStop { content: Option<String>, reason: String }` — The partial content accumulated and the specific reason for stopping the stream.
- `ToolCallStarted { name: String, args: String }` — Signals the initiation of a tool execution with its name and arguments.
- `ToolCallCompleted { name: String, args: String, result: String, elapsed_ms: u64 }` — Indicates successful completion including the name, arguments, result string, and execution duration in milliseconds.
- `ToolCallFailed { name: String, args: String, error: String }` — Signals an execution failure with details on the tool name, arguments, and error message.
- `ErrorOccurred(String)` — A general error event containing a descriptive message.
- `AgentTurnComplete` — Marks the end of a single agent reasoning cycle.
- `ChatStarted` / `ChatContinued` — Indicates the beginning or resumption of an ongoing chat session.
- `ToolResumed { tool_name: String, result: String }` — Signals the resumption of a previously paused tool with its name and resulting state.
- `ToolCallsProposed { session_id: String, calls: Vec<crate::agent::tools::ToolCall> }` — The core proposing one or more tool actions for user review within a specific session.
- `ToolPromptPresented { session_id: String, call: crate::agent::tools::ToolCall }` — Emitted when the policy requires explicit confirmation; persists in the audit log as a domain-owned fact.
- `ToolPromptCleared { session_id: String }` — Indicates that the current tool prompt is no longer active or has been reset.
- `ToolDecisionConfirmed { session_id: String, call: crate::agent::tools::ToolCall, allow_session: bool }` — Captures a user decision to execute a proposed tool, including whether it should be allowed for the entire session.
- `ToolDecisionDenied { session_id: String, call: crate::agent::tools::ToolCall }` — Captures a user decision to reject a proposed tool execution.

**Returns:**
This is an enumeration type and does not return a value; it is emitted to signal state transitions.

**Example:**
```rs
// Handling a stream of domain events in a listener loop
for event in event_stream {
    match event {
        DomainEvent::MessageChunk(chunk) => update_ui_buffer(&chunk),
        DomainEvent::ToolPromptPresented { call, .. } => show_confirmation_dialog(call),
        DomainEvent::ErrorOccurred(msg) => log_error(&msg),
        _ => {} // Handle other events as needed
    }
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SystemEvent](SystemEvent.md)
- [UIEvent](UIEvent.md)
- [AppEvent](AppEvent.md)
- [category](category.md)
- [serialize](serialize.md)
- [deserialize](deserialize.md)
<!-- OMEN:SEE_ALSO:END -->
