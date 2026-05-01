## session_set_llm_context_keep_last_messages

**Syntax:**
```rs
pub async fn session_set_llm_context_keep_last_messages(&self, keep_last: usize) -> Result<(), DomainError>
```

**Description:**
Sets the maximum number of recent messages to retain in the LLM context for the current session. This configuration controls how many previous turns are included when preparing a new prompt.

**Parameters:**
- `keep_last` — The number of most recent messages (e.g., conversation turns) to preserve in the context window.

**Returns:**
Indicates success or failure via a `Result<(), DomainError>`. Returns an error if the session cannot be accessed.

**Example:**
```rs
// Retain only the last 10 messages in the LLM context
session_set_llm_context_keep_last_messages(session, 10).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [session_arc](session_arc.md)
- [CommandBus](CommandBus.md)
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
- [set_session](set_session.md)
<!-- OMEN:SEE_ALSO:END -->
