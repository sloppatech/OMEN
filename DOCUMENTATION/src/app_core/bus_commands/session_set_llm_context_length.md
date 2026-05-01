## session_set_llm_context_length

**Syntax:**
```rs
pub async fn session_set_llm_context_length(&self, context_length: usize) -> Result<(), DomainError>
```

**Description:**
Asynchronously updates the LLM context length configuration for the current active session. This function modifies the underlying client settings to control the maximum number of tokens processed per request.

**Parameters:**
- `context_length` — The new desired context window size in tokens (usize).

**Returns:**
A `Result<(), DomainError>` indicating success or detailing any domain-specific errors encountered during the update.

**Example:**
```rs
// Set the LLM context length to 4096 tokens for the current session
session_set_llm_context_length(4096).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [session_arc](session_arc.md)
- [CommandBus](CommandBus.md)
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
- [set_session](set_session.md)
<!-- OMEN:SEE_ALSO:END -->
