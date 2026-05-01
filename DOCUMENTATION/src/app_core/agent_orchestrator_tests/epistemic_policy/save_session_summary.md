## save_session_summary

**Syntax:**
```rs
async fn save_session_summary(&self, session_id: &str, summary: &str) -> Result<(), DomainError>
```

**Description:**
Saves a concise summary of a completed user session associated with a specific ID. This function handles persistence logic for the session metadata.

**Parameters:**
- `session_id` — The unique identifier string corresponding to the session being summarized.
- `summary` — The textual summary content generated during the session, detailing key outcomes or interactions.

**Returns:**
A `Result<(), DomainError>` indicating success (`Ok(())`) or failure due to a domain-specific error.

**Example:**
```rs
let result = self.save_session_summary("user-123", "Completed task X successfully.");
match result {
    Ok(_) => println!("Summary saved."),
    Err(e) => eprintln!("Failed to save summary: {:?}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LlmSnapshot](LlmSnapshot.md)
- [CapturingEpistemicLlm](CapturingEpistemicLlm.md)
- [new](new.md)
- [snapshots](snapshots.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
<!-- OMEN:SEE_ALSO:END -->
