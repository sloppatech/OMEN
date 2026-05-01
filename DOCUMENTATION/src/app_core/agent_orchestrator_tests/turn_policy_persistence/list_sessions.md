## list_sessions

**Syntax:**
```rs
async fn list_sessions(&self) -> Result<Vec<(String, String, chrono::DateTime<chrono::Utc>, Option<String>)>, DomainError>
```

**Description:**
Retrieves a list of all currently persisted user sessions managed by the orchestrator. Each session entry contains identifying details and timestamps.

**Returns:**
A `Result` containing a vector (`Vec`) of tuples, where each tuple represents a session and includes its ID, associated user identifier, last activity timestamp, and an optional metadata string. It returns `DomainError` upon failure.

**Example:**
```rs
let sessions = self.list_sessions().await?;
for (id, _, timestamp, _) in sessions {
    println!("Session {} active since {}", id, timestamp);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [ResponsePlan](ResponsePlan.md)
- [CallSnapshot](CallSnapshot.md)
- [CapturingLlm](CapturingLlm.md)
- [snapshots](snapshots.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
<!-- OMEN:SEE_ALSO:END -->
