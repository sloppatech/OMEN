## Storage

**Syntax:**
```rs
pub trait Storage: Send + Sync {
    async fn create_session(&self, name: &str, model: &str) -> Result<String>;
    async fn save_message(&self, session_id: &str, msg: &Message) -> Result<()>;
    async fn load_session_history(&self, session_id: &str) -> Result<Vec<Message>>;
    async fn list_sessions(&self) -> Result<Vec<(String, String, DateTime<Utc>, Option<String>)>>;
    async fn load_session_summary(&self, session_id: &str) -> Result<Option<String>>;
    async fn save_session_summary(&self, session_id: &str, summary: &str) -> Result<()>;
    async fn delete_session(&self, session_id: &str) -> Result<()>;
    async fn rename_session(&self, session_id: &str, name: &str) -> Result<()>;
}
```

**Description:**
Defines the asynchronous interface for persistent storage operations related to user sessions and messages. It ensures thread-safe access (`Send + Sync`) for managing session lifecycle, message history, and summaries.

**Parameters:**
- `name` — The display name of the new session (used in `create_session`).
- `model` — The model identifier associated with the session (used in `create_session`).
- `session_id` — The unique identifier for a specific session across all methods.
- `msg` — A message object to be persisted (used in `save_message`).
- `summary` — Textual summary content for a session (used in `save_session_summary`).

**Returns:**
- `create_session` — Returns the generated unique ID (`String`) of the new session on success.
- `list_sessions` — Returns a vector of tuples containing `(Name, Model, Timestamp, Summary)` for all sessions.
- `load_session_history` — Returns a vector of `Message` objects associated with the session.
- `load_session_summary` — Returns an optional `String` containing the summary if it exists; otherwise `None`.
