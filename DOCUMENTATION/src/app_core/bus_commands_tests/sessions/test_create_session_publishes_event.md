## test_create_session_publishes_event

**Syntax:**
```rs
async fn test_create_session_publishes_event()
```

**Description:**
Verifies that executing an `AgentCommand::CreateSession` command results in a new session being stored and triggers the corresponding `SessionStarted` system event. The test asserts that exactly one session exists after execution and validates the format of the generated session ID.

**Parameters:**
- None

**Returns:**
- (None) - This is an asynchronous void function used for unit testing.

**Example:**
```rs
// Usage within a Rust test suite
#[tokio::test]
async fn test_create_session_publishes_event() {
    let (bus, event_bus, _, storage, _) = make_bus();
    let mut rx = event_bus.subscribe();

    bus.execute(AgentCommand::CreateSession {
        name: "test-session".to_string(),
        model: "test-model".to_string(),
    })
    .await
    .unwrap();

    // Verify storage update and event emission
    let sessions = storage.sessions.lock().unwrap();
    assert_eq!(sessions.len(), 1);

    let event = rx.try_recv().unwrap();
    match event {
        AppEvent::System(SystemEvent::SessionStarted(id)) => assert!(id.starts_with("sess-")),
        _ => panic!("Expected SessionStarted event"),
    }
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [test_delete_session_succeeds](test_delete_session_succeeds.md)
- [test_list_sessions_publishes_event](test_list_sessions_publishes_event.md)
- [test_load_session_publishes_history_loaded](test_load_session_publishes_history_loaded.md)
- [test_save_message_publishes_event](test_save_message_publishes_event.md)
<!-- OMEN:SEE_ALSO:END -->
