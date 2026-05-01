## chat_stream_locked

**Syntax:**
```rs
pub async fn chat_stream_locked(
    &self,
    messages: Vec<Message>,
    tools: Vec<serde_json::Value>,
) -> Result<(reqwest::Response, OwnedSemaphorePermit)>
```

**Description:**
Acquires a semaphore permit and initiates an asynchronous streaming chat session using the provided messages and tools. It returns the resulting HTTP response along with the acquired permit to ensure exclusive access during the stream lifecycle.

**Parameters:**
- `messages` — A vector of `Message` objects representing the conversation history.
- `tools` — A vector of JSON values defining available tools for the model to utilize.

**Returns:**
A result containing a tuple with the `reqwest::Response` (the streaming HTTP response) and an `OwnedSemaphorePermit`. The permit must be dropped when the stream is no longer needed or on error to release the gate lock.

**Example:**
```rs
let (response, _permit) = lm_instance.chat_stream_locked(messages, tools).await?;
// Process stream...
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Message](Message.md)
- [acquire_gate](acquire_gate.md)
- [chat_stream](chat_stream.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
<!-- OMEN:SEE_ALSO:END -->
