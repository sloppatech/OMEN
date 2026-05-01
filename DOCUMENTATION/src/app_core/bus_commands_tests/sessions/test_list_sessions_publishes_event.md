## test_list_sessions_publishes_event

**Syntax:**
```rs
async fn test_list_sessions_publishes_event()
```

**Description:**
Verifies that the `ListSessions` bus command correctly publishes a `SessionsListed` event containing only sessions excluding the specified ID. It confirms the system filters out the target session and notifies subscribers of the remaining list.

**Parameters:**
None.

**Example:**
```rs
// Minimal usage pattern for this test logic
let (bus, event_bus, _, storage, _) = make_bus();
let mut rx = event_bus.subscribe();

storage.create_session("A", "m").await.unwrap();
bus.execute(AgentCommand::ListSessions { exclude_session_id: Some(sid_a) }).await.unwrap();

if let AppEvent::System(SystemEvent::SessionsListed(list)) = rx.try_recv().unwrap() {
    // list contains all sessions except sid_a
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [test_create_session_publishes_event](test_create_session_publishes_event.md)
- [test_delete_session_succeeds](test_delete_session_succeeds.md)
- [test_load_session_publishes_history_loaded](test_load_session_publishes_history_loaded.md)
- [test_save_message_publishes_event](test_save_message_publishes_event.md)
<!-- OMEN:SEE_ALSO:END -->
