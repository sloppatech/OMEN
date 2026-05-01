## list_models

**Syntax:**
```rs
async fn list_models(&self) -> Result<Vec<String>, DomainError>
```

**Description:**
Retrieves a list containing the ID of the last known model, wrapped in an asynchronous `Result`. This is a test helper function used to verify model state.

**Parameters:**
- None

**Returns:**
A vector containing a single string (`Vec<String>`) representing the cached model ID, or a `DomainError` if the operation fails (though this implementation rarely fails).

**Example:**
```rs
// Usage in an async context
let models = support.list_models().await?;
assert_eq!(models.len(), 1);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockHealthLogs](MockHealthLogs.md)
- [tail_audit_log](tail_audit_log.md)
- [MockLlm](MockLlm.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
<!-- OMEN:SEE_ALSO:END -->
