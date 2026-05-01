## chat_complete

**Syntax:**
```rs
async fn chat_complete(&self, messages: Vec<Message>, tools: Vec<serde_json::Value>) -> Result<serde_json::Value, DomainError>
```

**Description:**
A test helper function that simulates a chat completion by returning a predefined empty response regardless of the input. It is used in unit tests to validate tool calling logic without executing actual AI inference.

**Parameters:**
- `messages` — A vector of message objects representing the conversation history (ignored in this implementation).
- `tools` — A vector of JSON values describing available tools (ignored in this implementation).

**Returns:**
A `Result` containing a JSON value with an empty content string inside the choices array, or a `DomainError` if the internal serialization fails.

**Example:**
```rs
// Usage within a test context
let response = orchestrator.chat_complete(messages, tools).await?;
assert!(response["choices"].as_array().unwrap()[0]["message"]["content"].is_empty());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlm](MockLlm.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
- [unload_model](unload_model.md)
- [MockStorage](MockStorage.md)
<!-- OMEN:SEE_ALSO:END -->
