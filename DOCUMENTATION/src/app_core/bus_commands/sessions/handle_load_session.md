## handle_load_session

**Syntax:**
```rs
pub(super) async fn handle_load_session(&self, session_id: String) -> Result<(), DomainError>
```

**Description:**
Retrieves a saved session from storage and restores its history, summary, and security context to the in-memory state. It also handles the optional re-injection of Structured Context Pipeline (SCP) data if configured for session resumption.

**Parameters:**
- `session_id` — The unique string identifier of the session to be loaded.

**Returns:**
`Result<(), DomainError>` — Returns `Ok(())` if the session is successfully restored and events are published, otherwise returns a `DomainError`.

**Example:**
```rs
// Loading an existing session into the command bus
let result = bus.handle_load_session("session-uuid-123".to_string()).await;

if let Err(e) = result {
    eprintln!("Failed to restore session: {}", e);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_save_message](handle_save_message.md)
- [handle_create_session](handle_create_session.md)
- [handle_list_sessions](handle_list_sessions.md)
- [handle_delete_session](handle_delete_session.md)
- [handle_rename_session](handle_rename_session.md)
<!-- OMEN:SEE_ALSO:END -->
