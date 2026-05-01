## session_set_llm_context_summarize

**Syntax:**
```rs
pub async fn session_set_llm_context_summarize(&self, enabled: bool) -> Result<(), DomainError>
```

**Description:**
Enables or disables the LLM context summarization feature for the current session. This is an asynchronous operation that modifies the client's internal state within a thread-safe lock.

**Parameters:**
- `enabled` — A boolean indicating whether to enable (`true`) or disable (`false`) context summarization.

**Returns:**
An empty `Result<(), DomainError>` indicating success or returning a domain-specific error if the session cannot be accessed.

**Example:**
```rs
// Enable context summarization for the current session
if let Err(e) = bus.session_set_llm_context_summarize(true).await {
    eprintln!("Failed to enable summarization: {:?}", e);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [session_arc](session_arc.md)
- [CommandBus](CommandBus.md)
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
- [set_session](set_session.md)
<!-- OMEN:SEE_ALSO:END -->
