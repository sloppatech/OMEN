## chat_complete_with_sampling

**Syntax:**
```rs
async fn chat_complete_with_sampling(
    &self,
    _messages: Vec<Message>,
    tools: Vec<Value>,
    temperature: f32,
) -> Result<Value, DomainError>
```

**Description:**
An internal async test helper that records the provided sampling configuration and tool definitions into mock state trackers. It retrieves a pre-configured mock response from an internal queue to simulate a chat completion.

**Parameters:**
- `_messages` — The sequence of messages passed to the function (ignored for mock purposes).
- `tools` — A list of tool definitions used to extract and record available tool names.
- `temperature` — The sampling temperature value, recorded in the `seen_temperatures` tracker.

**Returns:**
A `Result<Value, DomainError>` containing a pre-popped mock response from the internal queue, or a `Fatal` error if no mock responses are available.

**Example:**
```rs
// Usage within a test suite:
let result = agent.chat_complete_with_sampling(messages, tools_list, 0.7).await?;
assert!(result.is_ok());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlm](MockLlm.md)
- [new](new.md)
- [sampling_temperature](sampling_temperature.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
<!-- OMEN:SEE_ALSO:END -->
