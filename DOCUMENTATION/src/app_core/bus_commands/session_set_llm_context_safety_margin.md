## session_set_llm_context_safety_margin

**Syntax:**
```rs
pub async fn session_set_llm_context_safety_margin(&self, margin: usize) -> Result<(), DomainError>
```

**Description:**
Sets the LLM context safety margin for the current session to the specified value. This parameter controls how much additional context is retained beyond the immediate token window for safety buffer purposes.

**Parameters:**
- `margin` — The number of tokens or units to use as a safety margin in the LLM context configuration.

**Returns:**
An empty result (`Ok(())`) if successful, or an error describing why the update failed (e.g., invalid session state).

**Example:**
```rs
await session.set_llm_context_safety_margin(512)?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [session_arc](session_arc.md)
- [CommandBus](CommandBus.md)
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
- [set_session](set_session.md)
<!-- OMEN:SEE_ALSO:END -->
