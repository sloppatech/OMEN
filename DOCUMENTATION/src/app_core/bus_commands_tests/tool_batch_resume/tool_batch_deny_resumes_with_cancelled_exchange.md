## tool_batch_deny_resumes_with_cancelled_exchange

**Syntax:**
`async fn tool_batch_deny_resumes_with_cancelled_exchange()`

**Description:**
Tests that denying a tool execution prompt during a batch operation correctly marks the exchange as cancelled by the user. Verifies that this cancellation state is persisted in storage even when the system resumes operations.

**Parameters:**
None (This is a test function).

**Returns:**
N/A (Test function does not return a value; it asserts conditions on side effects).

**Example:**
```rs
// This function is an integration test and is invoked by the test runner.
// Example usage context:
#[tokio::test]
async fn test_batch_deny_resume() {
    // Test harness setup calls this specific test logic internally.
    tool_batch_deny_resumes_with_cancelled_exchange().await;
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [wait_for_event](wait_for_event.md)
- [tool_batch_autoexec_resumes_once_with_batched_results](tool_batch_autoexec_resumes_once_with_batched_results.md)
<!-- OMEN:SEE_ALSO:END -->
