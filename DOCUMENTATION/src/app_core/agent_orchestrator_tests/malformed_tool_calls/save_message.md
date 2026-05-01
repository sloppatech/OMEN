## save_message

**Syntax:**
```rs
save_message(&self, session_id: &str, msg: &Message) -> Result<(), DomainError>
```

**Description:**
Saves a specific message into a given conversation session context. This function handles the persistence of chat history or system messages.

**Parameters:**
- `session_id` — The unique identifier for the conversation session.
- `msg` — A reference to the `Message` object that needs to be saved.

**Returns:**
A `Result` indicating success (`Ok(())`) if the message was saved, or a `DomainError` otherwise.

**Example:**
```rs
// Assuming 'orchestrator' is an instance of the containing struct
let session_id = "test-session-123";
let new_message = Message::new("Hello", Sender::User);

match orchestrator.save_message(session_id, &new_message).await {
    Ok(_) => println!("Message saved successfully."),
    Err(e) => eprintln!("Failed to save message: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlmMalformedToolCalls](MockLlmMalformedToolCalls.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
- [unload_model](unload_model.md)
<!-- OMEN:SEE_ALSO:END -->
