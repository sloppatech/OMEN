## rename_session

**Syntax:**
```rs
async fn rename_session(&self, session_id: &str, name: &str) -> Result<(), DomainError>
```

**Description:**
Renames an existing session identified by `session_id` to the new specified `name`. This function is typically used within orchestration logic.

**Parameters:**
- `session_id` — The unique identifier of the session that needs renaming.
- `name` — The desired new name for the session.

**Returns:**
A `Result` indicating success (`Ok(())`) or a specific domain error if renaming fails.

**Example:**
```rs
// Assuming 'self' is an instance of the orchestrator
let result = self.rename_session("abc123xyz", "NewProjectSession").await;
match result {
    Ok(_) => println!("Session renamed successfully."),
    Err(e) => eprintln!("Failed to rename session: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlmMalformedToolCalls](MockLlmMalformedToolCalls.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
- [unload_model](unload_model.md)
<!-- OMEN:SEE_ALSO:END -->
