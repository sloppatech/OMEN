## test_complete_chat_streams_and_publishes

**Syntax:**
```rs
async fn test_complete_chat_streams_and_publishes()
```

**Description:**
Verifies that executing a complete chat command via the bus triggers the expected sequence of domain events, including message chunks, a completion marker, and an agent turn completion signal.

**Parameters:**
None.

**Example:**
```rs
// Minimal usage context within a test suite
async fn run_test() {
    let (bus, event_bus, _, _, _) = make_bus();
    let mut rx = event_bus.subscribe();
    
    bus.execute(AgentCommand::CompleteChat {
        messages: vec![Message { role: "user".to_string(), content: "hi".to_string(), ..Default::default() }],
        tools: vec![],
    })
    .await.unwrap();

    let mut events = Vec::new();
    while let Ok(e) = rx.try_recv() {
        events.push(e);
    }
    
    // Assertions verify the presence of streaming and completion events
    assert!(events.iter().any(|e| matches!(e, AppEvent::Domain(DomainEvent::MessageChunk(_)))));
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [test_cancel_generation_publishes_event](test_cancel_generation_publishes_event.md)
- [test_full_event_command_state_cycle](test_full_event_command_state_cycle.md)
<!-- OMEN:SEE_ALSO:END -->
