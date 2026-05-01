## execute

**Syntax:**
```rs
pub async fn execute(&self, command: AgentCommand) -> Result<(), DomainError>
```

**Description:**
Dispatches and handles a specific `AgentCommand` by routing it to the appropriate internal subsystems (LLM, storage, security, or tool orchestrators). It processes commands asynchronously for long-running tasks while synchronously handling streaming events and state updates via an event bus.

**Parameters:**
- `command` — The `AgentCommand` variant specifying the action to perform, such as starting a chat session, managing model lifecycle, executing tools, or persisting messages.

**Returns:**
`Result<(), DomainError>` — Returns `Ok(())` on successful dispatch and execution; returns a `DomainError` if a fatal error occurs during operations like model loading, storage access, or tool execution.

**Example:**
```rs
// Initiate a new chat session with user input
bus.execute(AgentCommand::StartChat { 
    input: "Explain quantum entanglement".to_string(), 
    session_id: "session_123".to_string() 
}).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
- [session_arc](session_arc.md)
- [session_set_history](session_set_history.md)
- [session_set_context_summary](session_set_context_summary.md)
- [security_snapshot](security_snapshot.md)
<!-- OMEN:SEE_ALSO:END -->
