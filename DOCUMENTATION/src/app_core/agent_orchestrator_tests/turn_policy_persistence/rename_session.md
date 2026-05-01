## rename_session

**Syntax:**
```rs
async fn rename_session(&self, session_id: &str, name: &str) -> Result<(), DomainError>
```

**Description:**
Renames an existing agent session identified by its ID to a new specified name.

**Parameters:**
- `session_id` — The unique identifier of the session to be renamed.
- `name` — The desired new name for the session.

**Returns:**
A result indicating success (`Ok(())`) or failure with a `DomainError`.

**Example:**
```rs
// Assuming 'self' is an initialized orchestrator instance
let result = self.rename_session("abc1234", "New Project Name").await;
match result {
    Ok(_) => println!("Session renamed successfully."),
    Err(e) => eprintln!("Failed to rename session: {}", e),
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
