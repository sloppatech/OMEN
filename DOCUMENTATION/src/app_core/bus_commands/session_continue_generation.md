## session_continue_generation

**Syntax:**
```rs
pub async fn session_continue_generation(&self, session_id: String) -> Result<(), DomainError>
```

**Description:**
Initiates the resumption of a previously interrupted generation process for a specific session. The function executes the continuation logic asynchronously via `tokio::spawn` to avoid blocking the caller, while capturing any domain errors and publishing them to the event bus.

**Parameters:**
- `session_id` — A unique string identifier corresponding to the active generation session to be resumed.

**Returns:**
- `Ok(())` if the background task was successfully spawned.
- `Err(DomainError)` if retrieving the current session state or configuration fails during the setup phase.

**Example:**
```rs
// Resume a generation for an existing session
let result = app_core.session_continue_generation("sess_12345".to_string()).await;
if let Err(e) = result {
    // Handle initialization failure (e.g., session not found)
}
// Note: Actual processing happens asynchronously in the background.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [session_arc](session_arc.md)
- [CommandBus](CommandBus.md)
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
- [set_session](set_session.md)
<!-- OMEN:SEE_ALSO:END -->
