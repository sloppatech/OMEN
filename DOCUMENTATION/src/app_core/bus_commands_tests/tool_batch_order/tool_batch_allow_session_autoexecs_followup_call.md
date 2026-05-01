## tool_batch_allow_session_autoexecs_followup_call

**Syntax:**
```rs
async fn tool_batch_allow_session_autoexecs_followup_call()
```

**Description:**
Verifies that confirming a tool call with `allow_session=true` permits the same tool to auto-execute in subsequent calls within the session without requiring further prompts. It ensures that once a user grants permission for a specific tool, future invocations of that tool bypass the confirmation stage automatically.

**Parameters:**
- None (This is an integration test function).

**Returns:**
N/A (Test assertion function).

**Example:**
```rs
// Minimal usage context:
let mut sec = bus.security.write().await;
sec.require_confirmation = true; // Force initial confirmation

bus.execute(AgentCommand::ToolBatchConfirm {
    session_id,
    call,
    allow_session: true,
}).await.unwrap();

// Subsequent calls to the same tool execute automatically
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [tool_batch_prompts_in_order_and_prompts_next_after_confirm](tool_batch_prompts_in_order_and_prompts_next_after_confirm.md)
<!-- OMEN:SEE_ALSO:END -->
