## test_index_codebase_publishes_events

**Syntax:**
```rs
async fn test_index_codebase_publishes_events()
```

**Description:**
Verifies that executing the `IndexCodecode` command triggers the indexer to run and subsequently publishes an `IndexStarted` event followed by an `IndexCompleted` event via the event bus.

**Parameters:**
None

**Returns:**
N/A (Test function)

**Example:**
```rs
// Usage within a test suite:
#[tokio::test]
async fn test_index_codebase_publishes_events() {
    let (bus, event_bus, _, _, indexer) = make_bus();
    let mut rx = event_bus.subscribe();

    bus.execute(AgentCommand::IndexCodebase).await.unwrap();

    assert!(indexer.indexed.load(Ordering::SeqCst));

    let e1 = rx.try_recv().unwrap();
    let e2 = rx.try_recv().unwrap();
    assert!(matches!(e1, AppEvent::System(SystemEvent::IndexStarted)));
    assert!(matches!(e2, AppEvent::System(SystemEvent::IndexCompleted)));
}
```
