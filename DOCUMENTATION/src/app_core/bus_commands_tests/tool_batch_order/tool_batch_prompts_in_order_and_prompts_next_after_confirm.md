## tool_batch_prompts_in_order_and_prompts_next_after_confirm

**Syntax:**
```rs
async fn tool_batch_prompts_in_order_and_prompts_next_after_confirm()
```

**Description:**
Verifies that when a tool batch is initiated with confirmation required, confirming the first tool triggers its execution and immediately presents the prompt for the subsequent tool in the queue. It ensures the sequence of events follows: clear prompts, present call 1, execute call 1, complete call 1, then present call 2.

**Parameters:**
None (This is a test function verifying bus behavior).

**Returns:**
N/A (Void return type for an `async fn`).

**Example:**
```rs
// Minimal usage within the test suite context
#[tokio::test]
async fn tool_batch_prompts_in_order_and_prompts_next_after_confirm() {
    // Setup and assertions as documented in src/app_core/bus_commands_tests/tool_batch_order.rs:6-70
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [tool_batch_allow_session_autoexecs_followup_call](tool_batch_allow_session_autoexecs_followup_call.md)
<!-- OMEN:SEE_ALSO:END -->
