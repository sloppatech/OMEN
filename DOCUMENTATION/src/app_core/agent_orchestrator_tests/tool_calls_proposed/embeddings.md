## embeddings

**Syntax:**
```rs
async fn embeddings(&self, model: &str, input: &str) -> Result<Vec<f32>, DomainError>
```

**Description:**
An asynchronous stub implementation that returns an empty vector of floating-point numbers. This function currently ignores the provided `model` and `input` parameters.

**Parameters:**
- `model` — The name or identifier of the embedding model to use (unused in this implementation).
- `input` — The text string intended for embedding generation (unused in this implementation).

**Returns:**
A `Result` containing an empty vector (`Vec<f32>`) on success, representing no embeddings generated.

**Example:**
```rs
// Usage example showing the function signature and immediate return of an empty list
let result = agent.embeddings("my-model", "test input").await?;
assert!(result.is_empty()); // Result is Vec<f32>()
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlm](MockLlm.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [load_model](load_model.md)
- [unload_model](unload_model.md)
- [MockStorage](MockStorage.md)
<!-- OMEN:SEE_ALSO:END -->
