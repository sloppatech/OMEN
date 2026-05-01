## create_session

**Syntax:**
```rs
async fn create_session(&self, name: &str, model: &str) -> Result<String, DomainError>
```

**Description:**
Initializes and returns a new session identifier based on the specified name and AI model.

**Parameters:**
- `name` — The desired human-readable name for the session.
- `model` — The identifier for the language model to be used by the session.

**Returns:**
A `Result<String, DomainError>` containing the unique string ID of the created session upon success.

**Example:**
```rs
let session_id = self.create_session("Test Chat", "gpt-4").await;
// session_id is Result<String, DomainError>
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
