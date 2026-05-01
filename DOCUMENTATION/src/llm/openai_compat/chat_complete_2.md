## chat_complete

**Syntax:**
```rs
pub async fn chat_complete(&self, messages: Vec<Message>, tools: Vec<Value>) -> Result<Value, DomainError>
```

**Description:**
Initiates an asynchronous LLM completion request using the provided conversation history and optional function calling tools. It wraps internal errors into a `DomainError::Retryable` variant for consistent error handling within the application domain.

**Parameters:**
- `messages` — A vector of `Message` objects representing the current state of the chat conversation.
- `tools` — A vector of JSON values defining available functions or tools the model can call during generation.

**Returns:**
A `Value` containing the completion response if successful, or a `DomainError` indicating a retryable failure condition.

**Example:**
```rs
// Initiating a chat with function calling support
let result = lm_instance.chat_complete(chat_history, available_tools).await?;
if let Ok(completion) = result {
    // Process the LLM response
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Message](Message.md)
- [chat_complete](chat_complete.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
<!-- OMEN:SEE_ALSO:END -->
