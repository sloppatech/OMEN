## handle_delete_session

**Syntax:**
```rs
pub(super) async fn handle_delete_session(&self, session_id: String) -> Result<(), DomainError>
```

**Description:**
Asynchronously removes a specific session from the underlying storage layer.

**Parameters:**
- `session_id` — The unique identifier of the session to be deleted.

**Returns:**
An empty `Result` on success, or a `DomainError` if the deletion fails.

**Example:**
```rs
handle_delete_session("session_abc_123".to_string()).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_save_message](handle_save_message.md)
- [handle_create_session](handle_create_session.md)
- [handle_list_sessions](handle_list_sessions.md)
- [handle_load_session](handle_load_session.md)
- [handle_rename_session](handle_rename_session.md)
<!-- OMEN:SEE_ALSO:END -->
