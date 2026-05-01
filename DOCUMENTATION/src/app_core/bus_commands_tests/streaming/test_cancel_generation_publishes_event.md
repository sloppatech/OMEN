## test_cancel_generation_publishes_event

**Syntax:**
```rs
async fn test_cancel_generation_publishes_event()
```

**Description:**
Verifies that executing a `CancelGeneration` command on the bus triggers an `ErrorOccurred` domain event containing a "cancelled" message.

**Parameters:**
None.

**Returns:**
This is an asynchronous test function and returns no value; it panics if the expected event is not received or if the error message does not match expectations.

**Example:**
```rs
// Usage within a test suite:
#[test]
async fn verify_cancel_generation() {
    let (bus, event_bus, _, _, _) = make_bus();
    bus.execute(AgentCommand::CancelGeneration).await.unwrap();
    // ... rest of assertion logic
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [test_complete_chat_streams_and_publishes](test_complete_chat_streams_and_publishes.md)
- [test_full_event_command_state_cycle](test_full_event_command_state_cycle.md)
<!-- OMEN:SEE_ALSO:END -->
