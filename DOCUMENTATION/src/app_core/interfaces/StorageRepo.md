## StorageRepo

**Syntax:**
```rs
pub trait StorageRepo: Send + Sync {
    async fn create_session(&self, name: &str, model: &str) -> Result<String, DomainError>;
    async fn save_message(&self, session_id: &str, msg: &Message) -> Result<(), DomainError>;
    async fn load_session_history(&self, session_id: &str) -> Result<Vec<Message>, DomainError>;
    async fn list_sessions(&self) -> Result<Vec<(String, String, chrono::DateTime<chrono::Utc>, Option<String>)>, DomainError>;
    async fn load_session_summary(&self, session_id: &str) -> Result<Option<String>, DomainError>;
    async fn save_session_summary(&self, session_id: &str, summary: &str) -> Result<(), DomainError>;
    async fn delete_session(&self, session_id: &str) -> Result<(), DomainError>;
    async fn rename_session(&self, session_id: &str, name: &str) -> Result<(), DomainError>;
}
```

**Description:**
Defines the asynchronous contract for persistent storage operations related to chat sessions and messages. It extends `Send` and `Sync` to ensure thread-safe access across concurrency boundaries.

**Parameters:**
- `name` — The human-readable identifier for a new session (`create_session`, `rename_session`).
- `model` — The model configuration name associated with the session (`create_session`).
- `session_id` — The unique identifier for an existing session (used by all methods).
- `msg` — The message object to be persisted (`save_message`).
- `summary` — A textual summary of the session content (`save_session_summary`).

**Returns:**
- `String` — The generated `session_id` on successful creation.
- `Vec<Message>` — A list of messages retrieved from history for a given session.
- `Vec<(String, String, DateTime<Utc>, Option<String>)>` — A list of tuples containing `(name, model, timestamp, summary)` for all available sessions.
- `Option<String>` — The stored summary if it exists; otherwise `None`.
- `Result<..., DomainError>` — Indicates success or provides a domain-specific error code on failure.

**Example:**
```rs
// Initialize repository and create a session
let repo: Box<dyn StorageRepo> = get_storage_repo();
let session_id = repo.create_session("New Chat", "gpt-4").await?;

// Save a message to the new session
repo.save_message(&session_id, &message).await?;

// List all available sessions
let sessions = repo.list_sessions().await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DomainError](DomainError.md)
- [fmt](fmt.md)
- [from](from.md)
- [StreamEvent](StreamEvent.md)
- [LlmModelInfo](LlmModelInfo.md)
- [LlmProvider](LlmProvider.md)
- [Indexer](Indexer.md)
- [HealthLogRepo](HealthLogRepo.md)
<!-- OMEN:SEE_ALSO:END -->
