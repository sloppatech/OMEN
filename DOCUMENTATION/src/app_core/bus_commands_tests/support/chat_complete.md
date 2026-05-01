## chat_complete

**Syntax:**
```rs
async fn chat_complete(&self, _messages: Vec<Message>, _tools: Vec<serde_json::Value>) -> Result<serde_json::Value, DomainError>
```

**Description:**
An asynchronous method that mocks a chat completion response regardless of the input messages or tools. It returns a predefined JSON structure containing a mock message content.

**Parameters:**
- `_messages` — A vector of `Message` objects (unused in this mock implementation).
- `_tools` — A vector of `serde_json::Value` representing tool definitions (unused in this mock implementation).

**Returns:**
A `Result<serde_json::Value, DomainError>` containing a JSON object with a "choices" array and a message body set to "mock", or an error if the domain logic fails.

**Example:**
```rs
let result = bus_instance.chat_complete(messages, tools).await?;
// Result contains: {"choices": [{"message": {"content": "mock"}}]}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockHealthLogs](MockHealthLogs.md)
- [tail_audit_log](tail_audit_log.md)
- [MockLlm](MockLlm.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
<!-- OMEN:SEE_ALSO:END -->
