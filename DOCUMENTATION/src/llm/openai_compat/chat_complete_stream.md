## chat_complete_stream

**Syntax:**
```rs
async fn chat_complete_stream(
    &self,
    messages: Vec<Message>,
    tools: Vec<Value>,
    sender: tokio::sync::mpsc::Sender<crate::app_core::interfaces::StreamEvent>
) -> Result<(), DomainError>
```

**Description:**
Consumes a streaming LLM response from LM Studio, parses Server-Sent Events (SSE), and forwards content chunks or tool call updates to the application via an async channel. It handles surrogate pair sanitization and aggregates incremental function arguments until the completion of a tool call sequence or final message.

**Parameters:**
- `messages` — The list of conversation turns (`Vec<Message>`) sent to the model for context.
- `tools` — A JSON array describing available function definitions (`Vec<Value>`).
- `sender` — An async channel sender used to emit `StreamEvent` variants (Chunks, ToolCalls, Stop) back to the application core.

**Returns:**
A `Result<(), DomainError>` indicating success or a fatal error if the stream fails or parsing cannot proceed.

**Example:**
```rs
// Usage within an LLM client wrapper
let sender = tokio::sync::mpsc::channel::<StreamEvent>(10).0;
lm_client.chat_complete_stream(
    current_messages, 
    available_tools, 
    sender
).await?;

// Consume events in the caller
while let Some(event) = recv.recv().await {
    match event {
        StreamEvent::Chunk(text) => println!("Text: {}", text),
        StreamEvent::Stop(content, reason) => { /* Handle completion */ },
        _ => {}
    }
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
- [new](new.md)
- [chat_stream](chat_stream.md)
<!-- OMEN:SEE_ALSO:END -->
