## tool_call_emits_started_and_failed_exactly_once_on_error

**Syntax:**
```rs
async fn tool_call_emits_started_and_failed_exactly_once_on_error()
```

**Description:**
Verifies that when a tool execution fails due to an invalid argument (e.g., missing file), the system emits exactly one `ToolCallStarted` event and one `ToolCallFailed` event, with zero `ToolCallCompleted` events. It also confirms that the underlying error message is correctly wrapped and preserved in the failure event.

**Parameters:**
None.

**Returns:**
This is a test function used for verification; it does not return a value but panics if assertions fail.

**Example:**
```rs
// Usage within a test suite:
#[tokio::test]
async fn verify_tool_failure_flow() {
    tool_call_emits_started_and_failed_exactly_once_on_error().await;
}
```
