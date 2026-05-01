## session_set_llm_set_llm_temperature

**Syntax:**
```rs
pub async fn session_set_llm_temperature(&self, temperature: f32) -> Result<(), DomainError>
```

**Description:**
Sets the LLM temperature parameter for the current active session. This configuration affects the randomness of model outputs and must be called within an asynchronous context.

**Parameters:**
- `temperature` — A floating-point value (0.0 to 1.0 typically) controlling the randomness of the LLM generation; higher values increase diversity, lower values make output more deterministic.

**Returns:**
- `Result<(), DomainError>` — Returns `Ok(())` if the temperature was successfully applied, or a `DomainError` describing why the operation failed (e.g., session not found).

**Example:**
```rs
// Minimal usage example
let result = bus.session_set_llm_temperature(0.75).await;
match result {
    Ok(_) => println!("Temperature set successfully."),
    Err(e) => eprintln!("Failed to set temperature: {}", e),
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
