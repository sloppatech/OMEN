## test_save_message_publishes_event

**Syntax:**
```rs
async fn test_save_message_publishes_event();
```

**Description:**
Verifies that executing a `SaveMessage` command persists the message to storage and triggers an associated system event. It confirms the session ID and content are stored correctly and that a matching `MessageSaved` event is published on the event bus.

**Parameters:**
None (This is a test function).

**Example:**
```rs
let (bus, event_bus, _, storage, _) = make_bus();
let mut rx = event_bus.subscribe();

// Execute save command
bus.execute(AgentCommand::SaveMessage { ... }).await.unwrap();

// Verify persistence and event emission
assert_eq!(storage.messages.lock().unwrap()[0].1, "hello");
match rx.try_recv().unwrap() {
    AppEvent::System(SystemEvent::MessageSaved { session_id }) => assert_eq!(session_id, "sess-1"),
    _ => panic!("Expected MessageSaved event"),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [test_create_session_publishes_event](test_create_session_publishes_event.md)
- [test_delete_session_succeeds](test_delete_session_succeeds.md)
- [test_list_sessions_publishes_event](test_list_sessions_publishes_event.md)
- [test_load_session_publishes_history_loaded](test_load_session_publishes_history_loaded.md)
<!-- OMEN:SEE_ALSO:END -->
