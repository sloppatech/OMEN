## handle_save_message

**Syntax:**
```rs
async fn handle_save_message(
    &self,
    session_id: String,
    msg: Message,
) -> Result<(), DomainError>
```

**Description:**
Persists a message to the underlying storage and publishes a `MessageSaved` system event to the event bus.

**Parameters:**
- `session_id` — The unique identifier of the session associated with the message.
- `msg` — The message object to be saved.

**Returns:**
Returns `Ok(())` upon successful persistence and event publication, or a `DomainError` if the storage operation fails.

**Example:**
```rs
self.handle_save_message(session_id, incoming_msg).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_create_session](handle_create_session.md)
- [handle_list_sessions](handle_list_sessions.md)
- [handle_load_session](handle_load_session.md)
- [handle_delete_session](handle_delete_session.md)
- [handle_rename_session](handle_rename_session.md)
<!-- OMEN:SEE_ALSO:END -->
