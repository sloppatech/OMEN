## chat_complete_stream

**Syntax:**
```rs
async fn chat_complete_stream(
    &self,
    messages: Vec<Message>,
    tools: Vec<serde_json::Value>,
    sender: tokio::sync::mpsc::Sender<StreamEvent>,
) -> Result<(), DomainError>
```

**Description:**
A test helper that simulates a streaming chat completion by sending mock events through the provided channel. Increments the stream call counter and yields predefined response chunks.

**Parameters:**
- `messages` — Vector of message objects to process in the conversation context
- `tools` — Array of tool definitions for function calling support
- `sender` — Channel sender used to transmit StreamEvent messages to the caller

**Returns:**
Description of the return value (functions only).
Result containing Ok on successful event transmission or DomainError if channel communication fails.

**Example:**
```rs
// mock streaming test
let stream = chat_complete_stream(messages, tools, tx).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockHealthLogs](MockHealthLogs.md)
- [tail_audit_log](tail_audit_log.md)
- [MockLlm](MockLlm.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
<!-- OMEN:SEE_ALSO:END -->
