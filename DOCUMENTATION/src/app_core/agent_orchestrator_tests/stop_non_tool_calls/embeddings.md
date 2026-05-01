## embeddings

**Syntax:**
```rs
async fn embeddings(&self, _model: &str, _input: &str) -> Result<Vec<f32>, DomainError>
```

**Description:**
Test stub implementation of the embedding provider interface. Returns an empty vector successfully without processing the provided model or input strings.

**Parameters:**
- `model` — Model identifier (unused in this stub).
- `input` — Text to embed (unused in this stub).

**Returns:**
A successful result containing an empty vector of 32-bit floats.

**Example:**
```rs
let embeddings = orchestrator.embeddings("test-model", "text").await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlmStop](MockLlmStop.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [load_model](load_model.md)
- [unload_model](unload_model.md)
- [NoopStorage](NoopStorage.md)
<!-- OMEN:SEE_ALSO:END -->
