## create_session

**Syntax:**
```rs
async fn create_session(&self, name: &str, model: &str) -> Result<String, DomainError>
```

**Description:**
Creates a new session with the specified name and model, returning a session identifier string. This is an asynchronous function used within agent orchestrator tests to initialize session contexts.

**Parameters:**
- `name` — The name of the session to create.
- `model` — The model identifier associated with the session.

**Returns:**
A `String` containing the generated session ID on success, or a `DomainError` if the creation fails.

**Example:**
```rs
let result = orchestrator.create_session("test_session", "model_v1").await?;
assert_eq!(result, "s");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlmStop](MockLlmStop.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
- [unload_model](unload_model.md)
<!-- OMEN:SEE_ALSO:END -->
