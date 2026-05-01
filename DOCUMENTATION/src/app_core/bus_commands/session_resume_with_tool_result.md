## session_resume_with_tool_result

**Syntax:**
```rs
pub async fn session_resume_with_tool_result(
    &self,
    session_id: String,
    result: String,
    tool_call: &crate::agent::tools::ToolCall,
) -> Result<(), DomainError>
```

**Description:**
Asynchronously resumes a session by processing the result of a previously executed tool call. It spawns an asynchronous task to run the agent orchestrator logic and publishes any domain errors encountered during processing.

**Parameters:**
- `session_id` — The unique identifier of the session to resume.
- `result` — The output string returned from the completed tool execution.
- `tool_call` — A reference to the `ToolCall` object containing metadata about the original tool invocation (cloned internally).

**Returns:**
Result indicating success or failure (DomainError) for initiating the process; actual processing errors are handled asynchronously within the spawned task and published as events.

**Example:**
```rs
// Minimal usage example context
let result: Result<(), DomainError> = session_manager
    .session_resume_with_tool_result(
        "sess-123".to_string(),
        "Task completed successfully.".to_string(),
        &tool_call_object,
    )
    .await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [session_arc](session_arc.md)
- [tools](tools.md)
- [CommandBus](CommandBus.md)
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
<!-- OMEN:SEE_ALSO:END -->
