## list_sessions

**Syntax:**
```rs
list_sessions(&self) -> Result<Vec<(String, String, chrono::DateTime<chrono::Utc>, Option<String>)>, DomainError>
```

**Description:**
Retrieves a list of all active or historical sessions managed by the agent orchestrator. Each session is represented as a tuple containing metadata like ID, owner, start time, and optional notes.

**Parameters:**
- None

**Returns:**
A `Result` containing either an empty vector of tuples representing the session data on success, or a `DomainError` if the listing operation fails.

**Example:**
```rs
let sessions = await self.list_sessions();
match sessions {
    Ok(vec) => println!("Found {} sessions.", vec.len()),
    Err(e) => eprintln!("Failed to list sessions: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EmptyMode](EmptyMode.md)
- [MockLlmEmptyAssistant](MockLlmEmptyAssistant.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
<!-- OMEN:SEE_ALSO:END -->
