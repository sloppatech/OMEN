## save_message

**Syntax:**
```rs
async fn save_message(&self, session_id: &str, msg: &Message) -> Result<(), DomainError>
```

**Description:**
Asynchronously persists a given message into the specified chat session. This function handles the core logic of recording conversation history.

**Parameters:**
- `session_id` — The unique identifier string for the conversation session where the message belongs.
- `msg` — A reference to the structured `Message` object that needs to be saved.

**Returns:**
A `Result` indicating success (`Ok(())`) or a specific `DomainError` if persistence fails.

**Example:**
```rs
// Assuming 'self' is an initialized orchestrator instance
let session_id = "user-123";
let message_to_save = Message::new("Hello world!");

match self.save_message(session_id, &message_to_save).await {
    Ok(_) => println!("Message saved successfully."),
    Err(e) => eprintln!("Failed to save message: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EmptyMode](EmptyMode.md)
- [MockLlmEmptyAssistant](MockLlmEmptyAssistant.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
<!-- OMEN:SEE_ALSO:END -->
