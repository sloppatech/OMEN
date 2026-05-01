## chat_complete_stream

**Syntax:**
```rs
async fn chat_complete_stream(self, messages: Vec<Message>, tools: Vec<serde_json::Value>, sender: tokio::sync::mpsc::Sender<StreamEvent>) -> Result<(), DomainError>
```

**Description:**
Streams the complete response content by sending discrete chunks of text and finally signaling completion via an `Done` event.

**Parameters:**
- `messages` — The conversation history or input messages (unused in current implementation).
- `tools` — A list of available tools for the agent (unused in current implementation).
- `sender` — The channel sender used to stream events back to the caller.

**Returns:**
Returns `Ok(())` upon successful streaming and completion signal, or a `DomainError` if an operational failure occurs.

**Example:**
```rs
// Assuming 'self' is an initialized agent orchestrator instance
chat_complete_stream(messages, tools, sender).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [chat_complete_stream](chat_complete_stream.md)
- [LlmSnapshot](LlmSnapshot.md)
- [CapturingEpistemicLlm](CapturingEpistemicLlm.md)
- [new](new.md)
- [snapshots](snapshots.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
<!-- OMEN:SEE_ALSO:END -->
