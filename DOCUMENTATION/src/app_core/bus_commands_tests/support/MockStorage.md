## MockStorage

**Syntax:**
```rs
pub struct MockStorage {
    pub sessions: Arc<std::sync::Mutex<Vec<(String, String, chrono::DateTime<Utc>, Option<String>)>>>,
    pub messages: Arc<std::sync::Mutex<Vec<(String, String)>>>,
}
```

**Description:**
A test helper struct providing thread-safe storage for session and message data using `Arc` and `Mutex`. It is used in bus command tests to simulate persistent state.

**Parameters:**
- `sessions` — A mutex-protected vector storing tuples of (user_id, session_id, timestamp, optional_metadata) for tracking active sessions.
- `messages` — A mutex-protected vector storing tuples of (channel_id, content) for tracking messages during tests.

**Returns:**
N/A

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockHealthLogs](MockHealthLogs.md)
- [tail_audit_log](tail_audit_log.md)
- [MockLlm](MockLlm.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
<!-- OMEN:SEE_ALSO:END -->
