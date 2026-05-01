## list_sessions

**Syntax:**
```rs
list_sessions(&self) -> Result<Vec<(String, String, chrono::DateTime<chrono::Utc>, Option<String>)>, DomainError>
```

**Description:**
Retrieves a list of currently active or recorded agent sessions. The returned vector contains tuples representing session details (e.g., Session ID, User ID, Start Time, Status).

**Parameters:**
- `self` — Reference to the instance containing the list_sessions method.

**Returns:**
A `Result` containing a vector of tuples, where each tuple represents a session and includes its unique identifier, associated user ID, start time (UTC), and optional status string.

**Example:**
```rs
let sessions = await orchestrator.list_sessions();
// sessions will be Vec<(String, String, DateTime<Utc>, Option<String>)>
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
