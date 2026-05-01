## session_send_message

**Syntax:**
```rs
pub async fn session_send_message(&self, session_id: String, input: String) -> Result<(), DomainError>
```

**Description:**
Asynchronously dispatches a user's text input to the agent orchestrator for processing within a specified session. The function spawns a background task to handle the execution and publishes domain errors via the event bus if they occur during processing.

**Parameters:**
- `session_id` — Unique identifier of the active conversation session.
- `input` — The user's text message or command to be processed by the agent.

**Returns:**
Result indicating success (`Ok(())`) or a failure encountered while initializing the request context (e.g., missing session). Processing errors within the spawned task are handled internally and do not propagate to this return value.

**Example:**
```rs
let result = app_core.session_send_message("sess_123".to_string(), "Hello, how can you help?".to_string()).await;
match result {
    Ok(()) => println!("Message queued for processing."),
    Err(e) => eprintln!("Failed to queue message: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [session_arc](session_arc.md)
- [CommandBus](CommandBus.md)
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
- [set_session](set_session.md)
<!-- OMEN:SEE_ALSO:END -->
