## create_session

**Syntax:**
```rs
async fn create_session(&self, name: &str, model: &str) -> Result<String, DomainError>
```

**Description:**
Initializes a new session context within the orchestrator using specified identifiers for naming and underlying AI model.

**Parameters:**
- `name` — The desired unique name for the session.
- `model` — The identifier string for the language model to be used by the session.

**Returns:**
A `Result` containing a string representing the newly created session ID upon success, or a `DomainError` if creation fails.

**Example:**
```rs
let session_id = self.create_session("test_run", "gpt-4").await?;
// session_id now holds the new session's unique identifier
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
