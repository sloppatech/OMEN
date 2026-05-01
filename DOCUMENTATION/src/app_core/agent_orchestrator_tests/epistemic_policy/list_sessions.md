## list_sessions

**Syntax:**
```rs
async fn list_sessions(&self) -> Result<Vec<(String, String, chrono::DateTime<chrono::Utc>, Option<String>)>, DomainError>
```

**Description:**
Asynchronously retrieves a list of currently active or past sessions managed by the orchestrator. The returned vector contains session details including ID, type, start time, and optional status information.

**Returns:**
A `Result` containing a `Vec` of tuples, where each tuple represents a session with its unique identifier, session type, UTC start time, and an optional status string.

**Example:**
```rs
// Call the function to get all sessions
let sessions = self.list_sessions().await?;
for (id, s_type, _, _) in sessions {
    println!("Found session: {}", id);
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
