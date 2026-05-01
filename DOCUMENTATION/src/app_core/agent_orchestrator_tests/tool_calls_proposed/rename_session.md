## rename_session

**Syntax:**
```rs
async fn rename_session(&self, session_id: &str, name: &str) -> Result<(), DomainError>
```

**Description:**
Asynchronously renames a session identified by its ID with the provided new name. This function is part of the agent orchestrator tool calls interface for test scenarios.

**Parameters:**
- `session_id` — The unique identifier of the session to rename
- `name` — The new name to assign to the session

**Returns:**
Result indicating success or failure, with DomainError describing any errors encountered during the rename operation.

**Example:**
```rs
// Usage in async context
rename_session(session_id, "New Session Name").await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlm](MockLlm.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
- [unload_model](unload_model.md)
<!-- OMEN:SEE_ALSO:END -->
