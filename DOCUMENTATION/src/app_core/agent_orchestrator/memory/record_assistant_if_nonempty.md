## record_assistant_if_nonempty

**Syntax:**
```rs
pub(super) async fn record_assistant_if_nonempty(
    session: &Arc<TokioMutex<Session>>,
    text: String,
) -> Option<Message>
```

**Description:**
Checks if the provided text contains non-whitespace content and, if so, persists it to the session history as an assistant message.

**Parameters:**
- `session` — A thread-safe, asynchronous mutex wrapper around the user session.
- `text` — The string content intended for the assistant's message record.

**Returns:**
Returns `Some(Message)` containing the recorded message if the input text is not empty; otherwise, returns `None`.

**Example:**
```rs
let response_text = String::from("Task completed successfully.");
let recorded_msg = record_assistant_if_nonempty(&session, response_text).await;

if let Some(msg) = recorded_msg {
    // Message was saved to history
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [promote_working_memory_to_episodic](promote_working_memory_to_episodic.md)
<!-- OMEN:SEE_ALSO:END -->
