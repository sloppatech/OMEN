## chat_complete_with_sampling

**Syntax:**
```rs
async fn chat_complete_with_sampling(
    &self,
    _messages: Vec<Message>,
    _tools: Vec<Value>,
    _temperature: f32,
) -> Result<Value, DomainError>
```

**Description:**
Attempts to perform a chat completion with per-request sampling temperature overrides. This default implementation indicates that the current provider does not support this feature and immediately returns an error.

**Parameters:**
- `messages` — A vector of message objects representing the conversation history.
- `tools` — A vector of tool definitions provided via JSON values.
- `temperature` — The desired sampling temperature as a floating-point number.

**Returns:**
A `DomainError::InvalidInput` indicating that provider-specific sampling overrides are not supported by this implementation.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DomainError](DomainError.md)
- [fmt](fmt.md)
- [from](from.md)
- [StreamEvent](StreamEvent.md)
- [LlmModelInfo](LlmModelInfo.md)
- [LlmProvider](LlmProvider.md)
- [supports_model_management](supports_model_management.md)
- [sampling_temperature](sampling_temperature.md)
<!-- OMEN:SEE_ALSO:END -->
