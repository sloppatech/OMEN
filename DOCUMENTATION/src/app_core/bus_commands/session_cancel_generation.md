## session_cancel_generation

**Syntax:**
```rs
pub async fn session_cancel_generation(&self) -> Result<(), DomainError>
```

**Description:**
Asynchronously cancels the current generation process for the active session. This function locks the session state and invokes the cancellation logic defined within that state.

**Returns:**
`Ok(())` if the cancellation was initiated successfully, or `DomainError` if the session could not be accessed or locked.

**Example:**
```rs
// Initiate cancellation of the current generation process
match session.session_cancel_generation().await {
    Ok(_) => println!("Generation cancelled."),
    Err(e) => eprintln!("Failed to cancel generation: {}", e),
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
