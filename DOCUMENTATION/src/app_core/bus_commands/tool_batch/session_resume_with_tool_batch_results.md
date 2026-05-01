## session_resume_with_tool_batch_results

**Syntax:**
```rs
pub(super) async fn session_resume_with_tool_batch_results(
    &self,
    session_id: String,
    exchanges: Vec<(ToolCall, String)>,
) -> Result<(), DomainError>
```

**Description:**
Asynchronously resumes a specific agent session by processing a batch of tool call results. It spawns the heavy-lifting `agent_orchestrator::run` logic in a background task and returns immediately upon successful submission. Any errors occurring during orchestration are caught and published as domain events via the event bus, ensuring the function itself does not propagate failures to the caller.

**Parameters:**
- `session_id` — The unique identifier of the session to resume.
- `exchanges` — A vector of tuples containing the original tool calls and their resulting string outputs to be processed by the agent.

**Returns:**
Returns `Ok(())` if the background task was successfully spawned; returns a `DomainError` if the initial session lookup or configuration retrieval fails.

**Example:**
```rs
// Assuming 'command_bus' is an instance of the type containing this method:
let exchanges = vec![
    (ToolCall::new("calculate", "1+1"), "2".to_string()),
];

match command_bus.session_resume_with_tool_batch_results(
    session_id.to_string(), 
    exchanges
).await {
    Ok(_) => println!("Batch processing task started."),
    Err(e) => eprintln!("Failed to start batch: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ToolBatch](ToolBatch.md)
- [progress_tool_batch](progress_tool_batch.md)
<!-- OMEN:SEE_ALSO:END -->
