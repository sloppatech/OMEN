## session_set_context_summary

**Syntax:**
```rs
pub async fn session_set_context_summary(&self, summary: Option<String>) -> Result<(), DomainError>
```

**Description:**
Asynchronously sets a human-readable context summary for the current session. This allows storing optional metadata describing the session's purpose or state.

**Parameters:**
- `summary` — An optional string containing the context description to store; set to `None` to clear it.

**Returns:**
`Result<(), DomainError>` — Returns `Ok(())` on success, or a `DomainError` if the session cannot be accessed or locked.

**Example:**
```rs
// Set a summary for the current session
ctx.session_set_context_summary(Some("User checkout process".to_string())).await?;

// Clear the context summary
ctx.session_set_context_summary(None).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [session_arc](session_arc.md)
- [CommandBus](CommandBus.md)
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
- [set_session](set_session.md)
<!-- OMEN:SEE_ALSO:END -->
