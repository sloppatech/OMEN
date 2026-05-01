## security_snapshot

**Syntax:**
```rs
pub async fn security_snapshot(&self) -> SecurityConfig;
```

**Description:**
Asynchronously retrieves a thread-safe clone of the current `SecurityConfig` stored within the bus command handler. This allows reading the configuration state without mutating it or blocking other operations.

**Parameters:**
- None

**Returns:**
A cloned instance of `SecurityConfig` representing the current security settings at the time of invocation.

**Example:**
```rs
let config = app_bus.security_snapshot().await;
if config.is_encryption_enabled() {
    // Proceed with secured operations
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CommandBus](CommandBus.md)
- [execute_tool_call](execute_tool_call.md)
- [new](new.md)
- [set_session](set_session.md)
- [set_llm_model](set_llm_model.md)
<!-- OMEN:SEE_ALSO:END -->
