## embeddings

**Syntax:**
```rs
async fn embeddings(&self, model: &str, input: &str) -> Result<Vec<f32>, DomainError>
```

**Description:**
Asynchronously retrieves embedding vectors for a given text input using a specified model. This implementation is a stub used in tests that returns a single zero-valued float.

**Parameters:**
- `model` — The identifier of the model to use for generating embeddings.
- `input` — The string content to be converted into an embedding vector.

**Returns:**
A result containing a `Vec<f32>` representing the embedding vector on success, or a `DomainError` if an operation fails.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockHealthLogs](MockHealthLogs.md)
- [tail_audit_log](tail_audit_log.md)
- [MockLlm](MockLlm.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [load_model](load_model.md)
<!-- OMEN:SEE_ALSO:END -->
