## session_set_llm_provider

**Syntax:**
```rs
pub async fn session_set_llm_provider(&self, provider: crate::config::LlmProviderType) -> Result<(), DomainError>
```

**Description:**
Asynchronously configures the LLM client within the current session to use a specified provider. This function updates the internal state of the session guard before returning success or an error.

**Parameters:**
- `provider` — The target language model provider type (`LlmProviderType`) to configure for the session's client.

**Returns:**
A `Result` indicating success (empty unit value) or a `DomainError` if the session cannot be accessed or locked.

**Example:**
```rs
// Set the LLM provider to OpenAI in an async context
let result: Result<(), DomainError> = app.session_set_llm_provider(LlmProviderType::OpenAI).await;
if let Err(e) = result {
    eprintln!("Failed to set provider: {}", e);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [session_arc](session_arc.md)
- [CommandBus](CommandBus.md)
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
- [set_session](set_session.md)
- [set_llm_model](set_llm_model.md)
- [set_session_async](set_session_async.md)
- [set_session_on_arc](set_session_on_arc.md)
<!-- OMEN:SEE_ALSO:END -->
