## save_session_summary

**Syntax:**
```rs
async fn save_session_summary(&self, session_id: &str, summary: &str) -> Result<(), DomainError>
```

**Description:**
Saves a concise summary of the current agent interaction to the specified session ID. This function is typically used for archival and debugging purposes.

**Parameters:**
- `session_id` — The unique identifier of the session to which the summary should be attached.
- `summary` — The generated string containing the operational summary text.

**Returns:**
A `Result` indicating success (`Ok(())`) if the summary was saved, or a `DomainError` otherwise.

**Example:**
```rs
// Assuming 'orchestrator' is an instance of the struct implementing this method
let result = orchestrator.save_session_summary("test-123", "Agent successfully completed task X.");
match result {
    Ok(()) => println!("Summary saved."),
    Err(e) => eprintln!("Failed to save summary: {:?}", e),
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
