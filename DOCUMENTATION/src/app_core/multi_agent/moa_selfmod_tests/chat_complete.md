## chat_complete

**Syntax:**
```rs
async fn chat_complete(
    &self,
    _messages: Vec<Message>,
    _tools: Vec<Value>,
) -> Result<Value, DomainError>
```

**Description:**
A stub implementation used in self-modification tests that always returns a fatal error to indicate an unexpected call. This method serves as a placeholder to verify failure handling when the completion logic is not yet implemented.

**Parameters:**
- `_messages` — The vector of conversation messages (unused).
- `_tools` — The vector of available tool definitions (unused).

**Returns:**
A `Result` containing a `DomainError::Fatal` with the message "unexpected chat_complete", indicating an unrecoverable state in this test context.

**Example:**
```rs
// Expected behavior in tests:
let result = agent.chat_complete(messages, tools).await;
assert!(result.is_err());
if let Err(DomainError::Fatal(msg)) = result {
    assert_eq!(msg, "unexpected chat_complete");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlm](MockLlm.md)
- [new](new.md)
- [sampling_temperature](sampling_temperature.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete_with_sampling](chat_complete_with_sampling.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
<!-- OMEN:SEE_ALSO:END -->
