## chat_complete_stream

**Syntax:**
```rs
async fn chat_complete_stream(
        &self,
        messages: Vec<Message>,
        tools: Vec<serde_json::Value>,
        sender: tokio::sync::mpsc::Sender<StreamEvent>
    ) -> Result<(), DomainError>
```

**Description:**
Simulates the completion stream when the agent is configured to output an empty response, sending either a `Done` or `Stop` event based on the internal mode.

**Parameters:**
- `messages` — The conversation history messages (unused in this implementation).
- `tools` — A list of available tools/functions (unused in this implementation).
- `sender` — The channel sender used to push stream events downstream.

**Returns:**
An empty `Result<(), DomainError>` indicating successful execution of the simulated stream event.

**Example:**
```rs
// Usage within a test environment where self is configured for a specific EmptyMode.
let sender = mpsc::channel(1).0;
self.chat_complete_stream(vec![], vec![], sender).await.unwrap();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EmptyMode](EmptyMode.md)
- [MockLlmEmptyAssistant](MockLlmEmptyAssistant.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
- [unload_model](unload_model.md)
<!-- OMEN:SEE_ALSO:END -->
