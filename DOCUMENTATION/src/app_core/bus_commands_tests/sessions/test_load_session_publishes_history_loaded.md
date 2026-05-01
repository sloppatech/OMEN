## test_load_session_publishes_history_loaded

**Syntax:**
```rs
async fn test_load_session_publishes_history_loaded()
```

**Description:**
Verifies that executing a `LoadSession` command triggers the correct sequence of events, specifically starting the session and loading the message history into the UI. It confirms that an existing user message is correctly propagated through the event bus.

**Parameters:**
None (Test function).

**Example:**
```rs
// Minimal usage context within a test suite:
bus.execute(AgentCommand::LoadSession { session_id: sid }).await.unwrap();

let e1 = rx.try_recv().unwrap(); // Expect SystemEvent::SessionStarted
let e2 = rx.try_recv().unwrap(); // Expect UIEvent::HistoryLoaded with "hi"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [test_create_session_publishes_event](test_create_session_publishes_event.md)
- [test_delete_session_succeeds](test_delete_session_succeeds.md)
- [test_list_sessions_publishes_event](test_list_sessions_publishes_event.md)
- [test_save_message_publishes_event](test_save_message_publishes_event.md)
<!-- OMEN:SEE_ALSO:END -->
