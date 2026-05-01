## save_session_summary

**Syntax:**
```rs
async fn save_session_summary(&self, session_id: &str, summary: &str) -> Result<(), DomainError>
```

**Description:**
Persists a summary of the current operational session using the provided unique identifier and text content. This method typically updates stored session metadata for later retrieval or auditing.

**Parameters:**
- `session_id` — The unique identifier string associated with the session whose summary is being saved.
- `summary` — The detailed textual summary generated during the session that needs to be persisted.

**Returns:**
A `Result<(), DomainError>` indicating success (`Ok(())`) if the summary was written correctly, or a `DomainError` otherwise.

**Example:**
```rs
// Assuming self refers to an orchestrator instance
let result = self.save_session_summary("user-abc-123", "Successfully processed all tasks.");
match result {
    Ok(_) => println!("Summary saved successfully."),
    Err(e) => eprintln!("Failed to save summary: {:?}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ResponsePlan](ResponsePlan.md)
- [CallSnapshot](CallSnapshot.md)
- [CapturingLlm](CapturingLlm.md)
- [new](new.md)
- [snapshots](snapshots.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
<!-- OMEN:SEE_ALSO:END -->
