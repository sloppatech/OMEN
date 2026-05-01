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
An asynchronous test helper function that simulates the completion of a chat stream by immediately sending a stop event. It discards input messages and tools, then notifies the caller via the provided sender channel to terminate with the reason "bye".

**Parameters:**
- `_messages` — A vector of incoming `Message` objects (ignored in this test implementation).
- `_tools` — A vector of JSON values representing available tools (ignored in this test implementation).
- `sender` — The asynchronous channel sender used to transmit `StreamEvent` messages back to the caller.

**Returns:**
`Result<(), DomainError>` — Returns `Ok(())` upon successfully sending the stop event, or a `DomainError` if the send operation fails.

**Example:**
```rs
// Usage within an async test scenario
let (tx, mut rx) = tokio::sync::mpsc::channel::<StreamEvent>(1);
agent_orchestrator.chat_complete_stream(messages, tools, tx).await?;

// The receiver will immediately get the Stop event with reason "bye"
match rx.recv().await {
    Some(StreamEvent::Stop(Some(reason), _)) => assert_eq!(reason, "bye"),
    _ => panic!("Expected Stop event"),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlmStop](MockLlmStop.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
- [unload_model](unload_model.md)
- [NoopStorage](NoopStorage.md)
<!-- OMEN:SEE_ALSO:END -->
