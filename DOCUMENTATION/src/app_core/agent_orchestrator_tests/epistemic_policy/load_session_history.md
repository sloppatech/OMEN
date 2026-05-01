## load_session_history

**Syntax:**
```rs
load_session_history(&self, session_id: &str) -> Result<Vec<Message>, DomainError>
```

**Description:**
Asynchronously retrieves the full message history associated with a given user session identifier. Returns an empty vector on success if no history is found.

**Parameters:**
- `session_id` — The unique identifier string corresponding to the desired chat or work session.

**Returns:**
A `Result` containing either a vector of `Message` objects (the history) or a `DomainError`.

**Example:**
```rs
let history = await agent_orchestrator.load_session_history("user-abcde");
match history {
    Ok(messages) => println!("Loaded {} messages.", messages.len()),
    Err(e) => eprintln!("Failed to load history: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [LlmSnapshot](LlmSnapshot.md)
- [CapturingEpistemicLlm](CapturingEpistemicLlm.md)
- [snapshots](snapshots.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
<!-- OMEN:SEE_ALSO:END -->
