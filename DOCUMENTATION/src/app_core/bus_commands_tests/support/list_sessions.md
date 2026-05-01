## list_sessions

**Syntax:**
```rs
async fn list_sessions(&self) -> Result<Vec<(String, String, chrono::DateTime<Utc>, Option<String>)>, DomainError>
```

**Description:**
Retrieves a cloned copy of the current session collection held within the bus command context. Returns a vector of tuples containing session identifiers, user data, timestamps, and optional metadata.

**Parameters:**
- None (instance method on `self`).

**Returns:**
A `Result` containing:
- On success: A `Vec` of tuples `(String, String, chrono::DateTime<Utc>, Option<String>)` representing session details.
- On failure: A `DomainError` indicating why the retrieval failed (though this implementation currently always succeeds).

**Example:**
```rs
// Usage within an async context
let sessions = bus_command.list_sessions().await?;
for (id, user, time, meta) in sessions {
    println!("Session {}: {} at {}", id, user, time);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockHealthLogs](MockHealthLogs.md)
- [tail_audit_log](tail_audit_log.md)
- [MockLlm](MockLlm.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
<!-- OMEN:SEE_ALSO:END -->
