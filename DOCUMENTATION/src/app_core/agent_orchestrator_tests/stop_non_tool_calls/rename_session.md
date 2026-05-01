## rename_session

**Syntax:**
```rs
async fn rename_session(&self, _session_id: &str, _name: &str) -> Result<(), DomainError>
```

**Description:**
Asynchronously initiates the renaming of a session to a new identifier. This operation returns immediately in test contexts but validates inputs against domain rules when active.

**Parameters:**
- `_session_id` — The unique identifier of the existing session to be renamed.
- `_name` — The string value representing the new name for the session.

**Returns:**
A `Result<(), DomainError>` indicating success (`Ok(())`) or failure due to domain constraints (e.g., invalid ID, duplicate name).

**Example:**
```rs
// Renaming a session within an orchestrator context
let result = agent.rename_session("sess_123", "New Session Name").await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlmStop](MockLlmStop.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
- [unload_model](unload_model.md)
<!-- OMEN:SEE_ALSO:END -->
