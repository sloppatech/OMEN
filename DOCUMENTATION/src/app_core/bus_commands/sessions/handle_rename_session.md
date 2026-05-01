## handle_rename_session

**Syntax:**
```rs
pub(super) async fn handle_rename_session(
    &self,
    session_id: String,
    name: String,
) -> Result<(), DomainError>
```

**Description:**
Asynchronously renames an existing session by updating its identifier in the storage layer.

**Parameters:**
- `session_id` — The unique string identifier of the session to be renamed.
- `name` — The new name to assign to the specified session.

**Returns:**
Returns `Ok(())` if the rename is successful, or a `DomainError` if the operation fails.

**Example:**
```rs
self.handle_rename_session("sess_01".to_string(), "Updated Session Name".to_string()).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_save_message](handle_save_message.md)
- [handle_create_session](handle_create_session.md)
- [handle_list_sessions](handle_list_sessions.md)
- [handle_load_session](handle_load_session.md)
- [handle_delete_session](handle_delete_session.md)
<!-- OMEN:SEE_ALSO:END -->
