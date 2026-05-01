## tool_batch_autoexec_resumes_once_with_batched_results

**Description:**
This test verifies that the CommandBus correctly resumes execution after processing a batch of tool calls and ensures that all resulting tool outputs are persisted to storage. It confirms that the system emits exactly one `ToolResumed` event for the entire batch and cleans up the batch record upon completion.

**Parameters:**
None (Unit Test Function)

**Example:**
```rs
// Minimal usage context: This function is invoked as a unit test within tool_batch_resume.rs
tool_batch_autoexec_resumes_once_with_batched_results().await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [wait_for_event](wait_for_event.md)
- [tool_batch_deny_resumes_with_cancelled_exchange](tool_batch_deny_resumes_with_cancelled_exchange.md)
<!-- OMEN:SEE_ALSO:END -->
