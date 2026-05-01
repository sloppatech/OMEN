## progress_tool_batch

**Syntax:**
```rs
pub(super) async fn progress_tool_batch(&self, session_id: &str) -> Result<(), DomainError>
```

**Description:**
Processes the next pending tool call for a specific session within an asynchronous loop. It handles auto-execution of safe tools, prompts the user for decisions on restricted actions, and resumes the session once all batched calls are finalized.

**Parameters:**
- `session_id` — The unique identifier of the current AI session to process.

**Returns:**
Indicates success or failure via `Result<(), DomainError>`. Returns immediately if no pending batches exist or if a user decision is required (via event notification).

**Example:**
```rs
// Initiate processing for an existing session batch
if let Err(e) = app_core.progress_tool_batch("session-123").await {
    log_error(e);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [session_resume_with_tool_batch_results](session_resume_with_tool_batch_results.md)
- [ToolBatch](ToolBatch.md)
<!-- OMEN:SEE_ALSO:END -->
