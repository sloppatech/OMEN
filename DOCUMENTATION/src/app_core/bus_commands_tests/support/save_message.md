## save_message

**Syntax:**
```rs
async fn save_message(&self, session_id: &str, msg: &Message) -> Result<(), DomainError>
```

**Description:**
Asynchronously stores a message and its associated session ID into the internal message collection. This function acquires a lock on the shared state before appending the new entry.

**Parameters:**
- `session_id` — The identifier for the current session to associate with the message.
- `msg` — A reference to the `Message` object containing the content to be saved.

**Returns:**
An empty result (`Ok(())`) indicating success, or a `DomainError` if an unexpected failure occurs during state access (though locking logic typically panics rather than returns errors in this implementation).

**Example:**
```rs
// Usage within an async context
bus_commands.save_message("session_123", &msg).await?;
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
