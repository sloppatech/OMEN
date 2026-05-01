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
Finalizes the chat completion stream by checking if the message history contains an epistemic policy prompt, saving this state snapshot, and sending a `Done` event.

**Parameters:**
- `messages` — The complete vector of messages used for the chat interaction.
- `tools` — A list of available tools (currently unused in the completion logic).
- `sender` — The transmitter handle used to send the final stream event indicating completion.

**Returns:**
Returns `Ok(())` if the completion signaling was successful, or a `DomainError` otherwise.

**Example:**
```rs
// After processing all messages and generating response content:
await self.chat_complete_stream(messages, tools, sender).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LlmSnapshot](LlmSnapshot.md)
- [snapshots](snapshots.md)
- [CapturingEpistemicLlm](CapturingEpistemicLlm.md)
- [new](new.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [embeddings](embeddings.md)
<!-- OMEN:SEE_ALSO:END -->
