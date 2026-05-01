## handle_list_sessions

**Syntax:**
```rs
pub(super) async fn handle_list_sessions(
    &self,
    exclude_session_id: Option<String>,
) -> Result<(), DomainError>
```

**Description:**
Retrieves all sessions from storage and publishes a `SessionsListed` event to the system event bus. It allows for filtering out a specific session from the resulting list.

**Parameters:**
- `exclude_session_id` — An optional string containing the ID of the session to be omitted from the broadcasted list.

**Returns:**
Returns `Ok(())` upon successful retrieval and publication, or a `DomainError` if storage access fails.

**Example:**
```rs
// List all sessions, excluding the current session
self.handle_list_sessions(Some("session_abc_123".to_string())).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_save_message](handle_save_message.md)
- [handle_create_session](handle_create_session.md)
- [handle_load_session](handle_load_session.md)
- [handle_delete_session](handle_delete_session.md)
- [handle_rename_session](handle_rename_session.md)
<!-- OMEN:SEE_ALSO:END -->
