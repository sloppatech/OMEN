## list_models

**Syntax:**
```rs
async fn list_models(&self) -> Result<Vec<String>, DomainError>
```

**Description:**
Mock implementation returning a static empty list of models for testing scenarios.

**Returns:**
A `Result` containing an empty vector wrapped in `Ok`.

**Example:**
```rs
let names = self.list_models().await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlmStop](MockLlmStop.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
- [unload_model](unload_model.md)
- [NoopStorage](NoopStorage.md)
<!-- OMEN:SEE_ALSO:END -->
