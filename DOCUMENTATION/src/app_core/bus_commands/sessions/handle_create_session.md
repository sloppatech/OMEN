## handle_create_session

**Syntax:**
```rs
async fn handle_create_session(
    &self,
    name: String,
    model: String,
) -> Result<(), DomainError>
```

**Description:**
Creates a new session in the storage layer and publishes a `SessionStarted` event to the system event bus.

**Parameters:**
- `name` — The name/identifier for the new session.
- `model` — The specific model string to associate with the session.

**Returns:**
Returns `Ok(())` upon successful creation and event publication, or a `DomainError` if the storage operation fails.

**Example:**
```rs
handle_create_session("chat_01".to_string(), "gpt-4".to_string()).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_save_message](handle_save_message.md)
- [handle_list_sessions](handle_list_sessions.md)
- [handle_load_session](handle_load_session.md)
- [handle_delete_session](handle_delete_session.md)
- [handle_rename_session](handle_rename_session.md)
<!-- OMEN:SEE_ALSO:END -->
