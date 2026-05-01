## session_set_llm_model

**Syntax:**
```rs
pub async fn session_set_llm_model(&self, model: String) -> Result<(), DomainError>
```

**Description:**
Sets the target language model for the active session. This function asynchronously acquires a lock on the shared session state to update the client configuration safely.

**Parameters:**
- `model` — The identifier or name of the LLM model to configure.

**Returns:**
- `Ok(())` if the operation completes successfully, otherwise returns a `DomainError` indicating failure (e.g., if the session is unavailable).

**Example:**
```rs
// Configure the session with a specific model
ctx.session_set_llm_model("gpt-4".to_string()).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [session_arc](session_arc.md)
- [CommandBus](CommandBus.md)
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
- [set_session](set_session.md)
<!-- OMEN:SEE_ALSO:END -->
