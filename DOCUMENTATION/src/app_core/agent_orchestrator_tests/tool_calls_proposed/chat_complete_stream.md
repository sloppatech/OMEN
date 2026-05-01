## chat_complete_stream

**Syntax:**
```rs
async fn chat_complete_stream(
    &self,
    _messages: Vec<Message>,
    _tools: Vec<serde_json::Value>,
    sender: tokio::sync::mpsc::Sender<StreamEvent>,
) -> Result<(), DomainError>
```

**Description:**
A test helper function that simulates a streaming chat completion response. It immediately sends a predefined JSON payload containing a tool call event to the provided channel and returns without error.

**Parameters:**
- `_messages` — A vector of incoming messages (unused in this simulation).
- `_tools` — A vector of available tools as JSON values (unused in this simulation).
- `sender` — An asynchronous send channel used to transmit the generated `StreamEvent`.

**Returns:**
An empty `Result<(), DomainError>` indicating successful completion or a domain error if sending fails.

**Example:**
```rs
// Usage within a test context:
let (tx, mut rx) = tokio::sync::mpsc::channel(1);
agent.call_chat_complete_stream(messages, tools, tx).await.unwrap();

let event = rx.recv().await;
assert!(matches!(event, Some(StreamEvent::Stop(Some(_), "tool_calls"))));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlm](MockLlm.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
- [unload_model](unload_model.md)
- [MockStorage](MockStorage.md)
<!-- OMEN:SEE_ALSO:END -->
