## load_session_history

**Syntax:**
```rs
async fn load_session_history(&self, session_id: &str) -> Result<Vec<Message>, DomainError>
```

**Description:**
Retrieves all messages associated with a specific `session_id` from the internal message store and returns them as a vector of formatted `Message` objects. If no matching sessions exist, an empty list is returned; errors are wrapped in a `Result`.

**Parameters:**
- `session_id: &str` — The unique identifier of the session for which to load history.

**Returns:**
A `Result` containing a `Vec<Message>` on success, or a `DomainError` if retrieval fails. Each returned message is normalized with `role` set to "user" and other fields (like tool calls) set to defaults.

**Example:**
```rs
// Minimal usage example
let history = app.load_session_history("sess_123").await?;
println!("Loaded {} messages for session sess_123", history.len());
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
