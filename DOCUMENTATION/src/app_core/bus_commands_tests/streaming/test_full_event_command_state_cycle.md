## test_full_event_command_state_cycle

**Syntax:**
```rs
async fn test_full_event_command_state_cycle() -> ()
```

**Description:**
Verifies the complete lifecycle of an application session by executing a sequence of commands (create, save message, index) and asserting that the system state updates correctly while emitting the expected stream of events.

**Parameters:**
None.

**Example:**
```rs
// Minimal usage within a test module:
#[tokio::test]
async fn test_full_event_command_state_cycle() {
    // Executes the full cycle logic defined in streaming.rs
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [test_cancel_generation_publishes_event](test_cancel_generation_publishes_event.md)
- [test_complete_chat_streams_and_publishes](test_complete_chat_streams_and_publishes.md)
<!-- OMEN:SEE_ALSO:END -->
