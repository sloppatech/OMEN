## AgentCommand

**Syntax:**
```rs
pub enum AgentCommand {
    StartChat { input: String, session_id: String },
    CompleteChat { messages: Vec<Message>, tools: Vec<Value> },
    LoadModel { model_id: String, context_length: Option<usize> },
    UnloadModel { model_id: String },
    RefreshModels,
    SaveMessage { session_id: String, msg: Message },
    CreateSession { name: String, model: String },
    ListSessions { exclude_session_id: Option<String> },
    LoadSession { session_id: String },
    DeleteSession { session_id: String },
    RenameSession { session_id: String, name: String },
    ExecuteTool { tool_call: ToolCall },
    BeginToolBatch { session_id: String, calls: Vec<ToolCall> },
    ToolBatchConfirm { session_id: String, call: ToolCall, allow_session: bool },
    ToolBatchDeny { session_id: String, call: ToolCall },
    LoadAuditTail { max_lines: usize },
    SetUnsafeSelfMod { enabled: bool },
    IndexCodebase,
    CancelGeneration,
}
```

**Description:**
Represents the set of commands available for controlling an AI agent's lifecycle, session management, and interaction capabilities. It handles operations ranging from chat initiation and model loading to tool execution batching and code indexing.

**Parameters:**
*   **StartChat**: `input` (user prompt), `session_id` (target conversation ID).
*   **CompleteChat**: `messages` (conversation history), `tools` (available tool definitions).
*   **LoadModel**: `model_id` (identifier of the model to load), `context_length` (optional context limit).
*   **UnloadModel**: `model_id` (identifier of the model to remove from memory).
*   **RefreshModels**: No parameters; triggers a scan for available models.
*   **SaveMessage**: `session_id` (target ID), `msg` (message data to persist).
*   **CreateSession**: `name` (new session title), `model` (default model for this session).
*   **ListSessions**: `exclude_session_id` (optional ID to filter out from results).
*   **LoadSession**: `session_id` (ID of the session to load into memory).
*   **DeleteSession**: `session_id` (ID of the session to remove permanently).
*   **RenameSession**: `session_id` (current ID), `name` (new title for the session).
*   **ExecuteTool**: `tool_call` (definition of the tool invocation).
*   **BeginToolBatch**: `session_id` (context owner), `calls` (list of pending tool calls).
*   **ToolBatchConfirm**: `session_id`, `call` (specific call to confirm), `allow_session` (flag for session-level permission).
*   **ToolBatchDeny**: `session_id`, `call` (specific call to reject).
*   **LoadAuditTail**: `max_lines` (number of recent audit log lines to retrieve).
*   **SetUnsafeSelfMod**: `enabled` (boolean flag to toggle unsafe self-modification mode).

**Example:**
```rs
// Example: Starting a new chat session with an input prompt
let cmd = AgentCommand::StartChat {
    input: "Explain the codebase".to_string(),
    session_id: "sess_001".to_string(),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CommandResult](CommandResult.md)
- [tool_result](tool_result.md)
<!-- OMEN:SEE_ALSO:END -->
