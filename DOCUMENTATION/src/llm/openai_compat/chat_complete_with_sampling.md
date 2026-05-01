## chat_complete_with_sampling

**Syntax:**
```rs
async fn chat_complete_with_sampling(
    &self,
    messages: Vec<Message>,
    tools: Vec<Value>,
    temperature: f32,
) -> Result<Value, DomainError>
```

**Description:**
Asynchronously performs a chat completion task with sampling enabled and an optional temperature parameter. It delegates the core logic to `chat_complete_with_gate` while converting fatal errors into `DomainError`.

**Parameters:**
- `messages` — A vector of `Message` objects representing the conversation history.
- `tools` — A vector of JSON values defining available tools for the model.
- `temperature` — Controls the randomness of the output (sampling intensity).

**Returns:**
A `Result` containing the completion response as a `Value` on success, or a `DomainError::Fatal` if the operation fails.

**Example:**
```rs
// Assuming 'self' refers to an instance implementing this method:
let result = instance.chat_complete_with_sampling(messages, tools, 0.7).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Message](Message.md)
- [chat_complete_with_gate](chat_complete_with_gate.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
- [OpenAiCompatClient](OpenAiCompatClient.md)
- [new](new.md)
- [mark_model_management_unsupported](mark_model_management_unsupported.md)
- [is_model_management_unsupported_status](is_model_management_unsupported_status.md)
<!-- OMEN:SEE_ALSO:END -->
